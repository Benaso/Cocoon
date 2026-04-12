use std::sync::Arc;

use anyhow::Result;
use tokio::net::UnixListener;
use tokio::sync::Mutex;

use cocoon_protocol::worker::WorkerMessage;

use crate::pool::manager::PoolManager;
use crate::task::service::build_demo_task;
use crate::worker::registry::{SharedStream, WorkerRegistry};
use crate::worker::transport::{recv_message, send_message};

pub async fn run(socket: &str) -> Result<()> {
    let _ = std::fs::remove_file(socket);

    let listener = UnixListener::bind(socket)?;
    println!("Daemon listening on {}", socket);

    let registry = WorkerRegistry::new();
    let pool = Arc::new(Mutex::new(PoolManager::new()));

    // daemon 自己先拉起一个 worker
    {
        let mut pool_guard = pool.lock().await;
        pool_guard.ensure_one_worker(socket).await?;
    }

    loop {
        let (stream, _) = listener.accept().await?;
        let registry = registry.clone();

        tokio::spawn(async move {
            println!("Worker connected");

            let shared_stream: SharedStream = Arc::new(Mutex::new(stream));

            // 先拿注册消息
            let first_msg = {
                let mut locked = shared_stream.lock().await;
                match recv_message(&mut locked).await {
                    Ok(msg) => msg,
                    Err(err) => {
                        eprintln!("failed to read first message: {err}");
                        return;
                    }
                }
            };

            let sandbox_id = match first_msg {
                WorkerMessage::Register { sandbox_id } => {
                    println!("Worker registered: {}", sandbox_id);
                    sandbox_id
                }
                other => {
                    eprintln!("unexpected first message: {:?}", other);
                    return;
                }
            };

            // 注册到 registry
            registry
                .insert(sandbox_id.clone(), shared_stream.clone())
                .await;

            // 立即发送一个 demo task
            {
                let msg = build_demo_task();
                let mut locked = shared_stream.lock().await;
                if let Err(err) = send_message(&mut locked, &msg).await {
                    eprintln!("failed to send task to worker {sandbox_id}: {err}");
                    return;
                }
                println!("Task sent to worker {}", sandbox_id);
            }

            // 持续接收 worker 返回
            loop {
                let msg = {
                    let mut locked = shared_stream.lock().await;
                    match recv_message(&mut locked).await {
                        Ok(msg) => msg,
                        Err(err) => {
                            eprintln!("worker {sandbox_id} disconnected: {err}");
                            break;
                        }
                    }
                };

                match msg {
                    WorkerMessage::Result { task_id, output } => {
                        println!(
                            "Worker {} completed task {} with result: {}",
                            sandbox_id, task_id, output
                        );
                    }
                    WorkerMessage::Register { sandbox_id } => {
                        println!("duplicate register from worker: {}", sandbox_id);
                    }
                    WorkerMessage::RunTask { .. } => {
                        eprintln!("daemon should not receive RunTask from worker");
                    }
                }
            }
        });
    }
}
