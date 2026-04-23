use std::sync::Arc;
use anyhow::Result;

use tokio::net::UnixListener;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

use cocoon_protocol::worker::WorkerMessage;

use crate::pool::manager::PoolManager;
use crate::task::service::build_task;
use crate::worker::registry::{SharedStream, WorkerRegistry};
use crate::worker::transport::{recv_message, send_message};

pub async fn run(socket: &str) -> Result<()> {
    let _ = std::fs::remove_file(socket);

    let listener = UnixListener::bind(socket)?;
    println!("Daemon listening on {}", socket);

    let registry = WorkerRegistry::new();
    let pool = Arc::new(Mutex::new(PoolManager::new()));

    // 启动 3 个 worker
    {
        let mut guard = pool.lock().await;
        guard.ensure_workers(socket, 3).await?;
        println!("Spawned {} workers", guard.total());
    }

    // 接收 worker 连接并注册
    {
        let registry = registry.clone();

        tokio::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.unwrap();

                let shared_stream: SharedStream = Arc::new(Mutex::new(stream));

                let first_msg = {
                    let mut locked = shared_stream.lock().await;
                    recv_message(&mut locked).await.unwrap()
                };

                match first_msg {
                    WorkerMessage::Register { sandbox_id } => {
                        println!("Worker registered: {}", sandbox_id);

                        registry
                            .insert(sandbox_id.clone(), shared_stream.clone())
                            .await;
                    }
                    other => {
                        eprintln!("unexpected first message: {:?}", other);
                    }
                }
            }
        });
    }

    // 等待全部 worker 注册完成
    loop {
        let ready = registry.len().await;

        if ready >= 3 {
            println!("All workers registered");
            break;
        }

        println!("Waiting workers... {}/3", ready);
        sleep(Duration::from_millis(300)).await;
    }

    // 轮询发送 10 个任务，并立即等待对应 worker 回包
    for i in 1..=10 {
        let target = {
            let mut guard = pool.lock().await;
            guard.next_worker()
        };

        if let Some(worker_id) = target {
            if let Some(stream) = registry.get(&worker_id).await {
                let task = build_task(i);

                {
                    let mut locked = stream.lock().await;
                    send_message(&mut locked, &task).await?;
                    println!("Dispatch task-{} -> {}", i, worker_id);

                    let msg = recv_message(&mut locked).await?;

                    match msg {
                        WorkerMessage::Result { task_id, output } => {
                            println!(
                                "[{}] completed {} => {}",
                                worker_id, task_id, output
                            );
                        }
                        other => {
                            eprintln!(
                                "[{}] unexpected response after dispatch: {:?}",
                                worker_id, other
                            );
                        }
                    }
                }
            }
        }

        sleep(Duration::from_millis(300)).await;
    }

    loop {
        sleep(Duration::from_secs(60)).await;
    }
}
