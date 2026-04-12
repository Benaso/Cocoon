use anyhow::Result;
use tokio::net::UnixStream;

use cocoon_protocol::frame::{read_frame, write_frame};
use cocoon_protocol::worker::WorkerMessage;

pub async fn send_message(stream: &mut UnixStream, msg: &WorkerMessage) -> Result<()> {
    let data = serde_json::to_vec(msg)?;
    write_frame(stream, &data).await?;
    Ok(())
}

pub async fn recv_message(stream: &mut UnixStream) -> Result<WorkerMessage> {
    let data = read_frame(stream).await?;
    let msg: WorkerMessage = serde_json::from_slice(&data)?;
    Ok(msg)
}
