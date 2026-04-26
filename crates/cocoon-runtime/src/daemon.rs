use std::sync::Arc;

use anyhow::Result;
use cocoon_protocol::worker::WorkerMessage;
use cocoon_types::pool::PoolConfig;
use tokio::net::UnixListener;
use tokio::sync::Mutex;
use tokio::time::{Duration, sleep};

use crate::daemon_api;
use crate::pool::manager::PoolManager;
use crate::task::service::TaskService;
use crate::worker::registry::{SharedStream, WorkerRegistry};
use crate::worker::transport::recv_message;

pub async fn run(socket: &str) -> Result<()> {
    let worker_socket = format!("{socket}.worker");
    let _ = std::fs::remove_file(&worker_socket);

    let worker_listener = UnixListener::bind(&worker_socket)?;
    println!("Worker listener on {}", worker_socket);

    let registry = WorkerRegistry::new();
    let pool = Arc::new(Mutex::new(PoolManager::new(PoolConfig::new(3, 3))));

    {
        let registry = registry.clone();

        tokio::spawn(async move {
            loop {
                match accept_worker(&worker_listener, &registry).await {
                    Ok(()) => {}
                    Err(err) => eprintln!("worker accept error: {err}"),
                }
            }
        });
    }

    {
        let mut guard = pool.lock().await;
        guard.ensure_core_size(&worker_socket).await?;
        println!("Spawned {} workers", guard.total());
    }

    wait_for_workers(&registry, 3).await;

    let task_service = TaskService::new(worker_socket, pool, registry);
    daemon_api::serve(socket.to_string(), task_service).await
}

async fn accept_worker(listener: &UnixListener, registry: &WorkerRegistry) -> Result<()> {
    let (stream, _) = listener.accept().await?;
    let shared_stream: SharedStream = Arc::new(Mutex::new(stream));

    let first_msg = {
        let mut locked = shared_stream.lock().await;
        recv_message(&mut locked).await?
    };

    match first_msg {
        WorkerMessage::RegisterWorker { sandbox_id, .. } => {
            println!("Worker registered: {}", sandbox_id);
            registry.insert(sandbox_id, shared_stream).await;
        }
        other => {
            eprintln!("unexpected first worker message: {:?}", other);
        }
    }

    Ok(())
}

async fn wait_for_workers(registry: &WorkerRegistry, expected: usize) {
    loop {
        let ready = registry.len().await;

        if ready >= expected {
            println!("All workers registered");
            break;
        }

        println!("Waiting workers... {}/{}", ready, expected);
        sleep(Duration::from_millis(300)).await;
    }
}
