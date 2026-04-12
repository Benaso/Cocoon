use tokio::net::UnixListener;
use anyhow::Result;

use cocoon_protocol::worker::WorkerMessage;
use crate::task::service::build_demo_task;
use crate::worker::transport::{recv_message, send_message};

// - Listen on a socket
// - Receive messages from workers
// - Print logs
pub async fn run(socket: &str) -> Result<()> {
    let _ = std::fs::remove_file(socket);

    let listener = UnixListener::bind(socket)?;
    println!("Daemon listening on {}", socket);

    loop {
        let(mut stream, _) = listener.accept().await?;

        tokio::spawn(async move {
            println!("Worker connected");

            // must first receive the registration
            let firstMsg = match recv_message(&mut stream).await {
                Ok(msg) => msg,
                Err(err) => {
                    eprintln!("failed to read first message: {err}");
                    return;
                }
            };

            match firstMsg {
                // When a registration message is received, immediately send the task to the worker process
                WorkerMessage::Register { sandbox_id } => {
                    println!("Worker registered: {}", sandbox_id);

                    // first version: daemon can send demo msg to worker
                    let taskMsg = build_demo_task();

                    if let Err(err) = send_message(&mut stream, &taskMsg).await {
                        eprintln!("failed to send task: {err}");
                        return;
                    }

                    println!("Task sent to worker");
                }
                other => {
                    eprintln!("unexpected first message: {:?}", other);
                    return;
                }
            }

            // then wait for worker return
            loop {
                let msg = match recv_message(&mut stream).await {
                    Ok(msg) => msg,
                    Err(err) => {
                        eprintln!("worker disconnected: {err}");
                        break;
                    }
                };

                match msg {
                    WorkerMessage::Register { sandbox_id } => {
                        println!("duplicate register from worker: {}", sandbox_id);
                    }
                    WorkerMessage::Result { task_id, output } => {
                        println!("Task {} Result: {}", task_id, output);
                    }
                    WorkerMessage::RunTask { .. } => {
                        eprintln!("daemon should not receive RunTask from worker");
                    }
                }
            }
        });
    }
}
