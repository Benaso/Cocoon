use anyhow::Result;
use cocoon_protocol::api::{DaemonRequest, DaemonResponse};
use cocoon_protocol::frame::{read_frame, write_frame};
use tokio::net::{UnixListener, UnixStream};

use crate::task::service::TaskService;

pub async fn serve(socket_path: String, task_service: TaskService) -> Result<()> {
    let _ = std::fs::remove_file(&socket_path);
    let listener = UnixListener::bind(&socket_path)?;
    println!("Daemon API listening on {}", socket_path);

    loop {
        let (stream, _) = listener.accept().await?;
        let task_service = task_service.clone();

        tokio::spawn(async move {
            if let Err(err) = handle_client(stream, task_service).await {
                eprintln!("daemon api client error: {err}");
            }
        });
    }
}

async fn handle_client(mut stream: UnixStream, task_service: TaskService) -> Result<()> {
    let request = recv_request(&mut stream).await?;

    let response = match request {
        DaemonRequest::SubmitTask(task) => match task_service.submit_task(task).await {
            Ok(result) => DaemonResponse::TaskResult(result),
            Err(err) => DaemonResponse::Error {
                message: err.to_string(),
            },
        },
    };

    send_response(&mut stream, &response).await
}

async fn recv_request(stream: &mut UnixStream) -> Result<DaemonRequest> {
    let frame = read_frame(stream).await?;
    Ok(serde_json::from_slice(&frame)?)
}

async fn send_response(stream: &mut UnixStream, response: &DaemonResponse) -> Result<()> {
    let frame = serde_json::to_vec(response)?;
    write_frame(stream, &frame).await
}
