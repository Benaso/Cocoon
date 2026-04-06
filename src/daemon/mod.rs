#[cfg(target_os = "linux")]
pub mod pool;
#[cfg(target_os = "linux")]
pub mod sandbox;
#[cfg(target_os = "linux")]
pub mod ipc;

#[cfg(target_os = "linux")]
use anyhow::{Context, Result};
#[cfg(target_os = "linux")]
use std::sync::Arc;
#[cfg(target_os = "linux")]
use tokio::net::UnixListener;
#[cfg(target_os = "linux")]
use tokio::sync::Mutex;

#[cfg(target_os = "linux")]
pub struct Daemon {
    pool: Arc<Mutex<pool::SandboxPool>>,
    socket_path: String,
}

#[cfg(target_os = "linux")]
impl Daemon {
    pub fn new(socket_path: &str, pool_size: usize) -> Self {
        Self {
            pool: Arc::new(Mutex::new(pool::SandboxPool::new(pool_size))),
            socket_path: socket_path.to_string(),
        }
    }

    pub async fn run(&self) -> Result<()> {
        let listener = UnixListener::bind(&self.socket_path)
            .context("Failed to bind socket")?;

        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    self.handle_connection(stream).await?;
                }
                Err(e) => {
                    tracing::error!("Accept error: {}", e);
                }
            }
        }
    }

    async fn handle_connection(&self, stream: tokio::net::UnixStream) -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await?;

        let request: ipc::ExecRequest = serde_json::from_slice(&buf)?;

        let result = self.execute_request(&request).await?;

        let response = serde_json::to_vec(&result)?;
        stream.write_all(&response).await?;

        Ok(())
    }

    async fn execute_request(&self, req: &ipc::ExecRequest) -> Result<ipc::ExecResult> {
        let start = std::time::Instant::now();

        let exit_code = 0;
        let stdout = "Hello from sandbox\n".to_string();
        let stderr = String::new();

        Ok(ipc::ExecResult {
            cmd: "result".to_string(),
            id: req.id.clone(),
            exit_code,
            stdout,
            stderr,
            execution_time_ms: start.elapsed().as_millis() as u64,
        })
    }
}
