use tokio::net::UnixListener;
use anyhow::Result;
use cocoon_protocol::frame::read_frame;
use cocoon_protocol::worker::WorkerMessage;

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
            loop {
                let data = match read_frame(&mut stream).await {
                    Ok(d) => d,
                    Err(_) => break,
                };

                let msg: WorkerMessage = serde_json::from_slice(&data).unwrap();

                match msg {
                    WorkerMessage::Register { sandbox_id } => {
                        println!("Worker registered: {}", sandbox_id);
                    }
                    WorkerMessage::Result { task_id, output } => {
                        println!("Task {} Result: {}", task_id, output);
                    }
                }
            }
        });
    }
}
