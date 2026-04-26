use std::sync::Arc;

use anyhow::Result;
use cocoon_protocol::worker::WorkerMessage;
use cocoon_types::pool::PoolConfig;
use cocoon_types::task::TaskRequest;
use serde_json::json;
use tokio::net::UnixListener;
use tokio::sync::Mutex;
use tokio::time::{Duration, sleep};

use crate::pool::manager::PoolManager;
use crate::task::service::TaskService;
use crate::worker::registry::{SharedStream, WorkerRegistry};
use crate::worker::transport::recv_message;

pub async fn run(socket: &str) -> Result<()> {
    let _ = std::fs::remove_file(socket);

    let listener = UnixListener::bind(socket)?;
    println!("Daemon listening on {}", socket);

    let registry = WorkerRegistry::new();
    let pool = Arc::new(Mutex::new(PoolManager::new(PoolConfig::new(3, 3))));

    {
        let mut guard = pool.lock().await;
        guard.ensure_core_size(socket).await?;
        println!("Spawned {} workers", guard.total());
    }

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
                    WorkerMessage::RegisterWorker { sandbox_id, .. } => {
                        println!("Worker registered: {}", sandbox_id);
                        registry.insert(sandbox_id, shared_stream.clone()).await;
                    }
                    other => {
                        eprintln!("unexpected first message: {:?}", other);
                    }
                }
            }
        });
    }

    loop {
        let ready = registry.len().await;

        if ready >= 3 {
            println!("All workers registered");
            break;
        }

        println!("Waiting workers... {}/3", ready);
        sleep(Duration::from_millis(300)).await;
    }

    let task_service = TaskService::new(socket.to_string(), pool.clone(), registry.clone());

    for i in 1..=10 {
        let task = TaskRequest {
            task_id: format!("task-{}", i),
            task_type: "echo".to_string(),
            payload: json!({
                "task_no": i,
                "message": "hello from task service"
            }),
            timeout_ms: 30_000,
        };

        let result = task_service.submit_task(task).await?;
        println!("Task completed: {:?}", result);

        sleep(Duration::from_millis(300)).await;
    }

    loop {
        sleep(Duration::from_secs(60)).await;
    }
}
