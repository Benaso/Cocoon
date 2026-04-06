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
use serde_json;
#[cfg(target_os = "linux")]
use tokio::net::UnixListener;
#[cfg(target_os = "linux")]
use tokio::sync::Mutex;

#[cfg(target_os = "linux")]
pub struct Daemon {
    pool: Arc<Mutex<pool::SandboxPool>>,
    socket_path: String,
    running: std::sync::atomic::AtomicBool,
}

#[cfg(target_os = "linux")]
impl Daemon {
    pub fn new(socket_path: &str, pool_size: usize) -> Self {
        Self {
            pool: Arc::new(Mutex::new(pool::SandboxPool::new(pool_size))),
            socket_path: socket_path.to_string(),
            running: std::sync::atomic::AtomicBool::new(true),
        }
    }

    pub async fn run(&self) -> Result<()> {
        let listener = UnixListener::bind(&self.socket_path)
            .context("Failed to bind socket")?;

        while self.running.load(std::sync::atomic::Ordering::SeqCst) {
            match listener.accept().await {
                Ok((stream, _)) => {
                    if let Err(e) = self.handle_connection(stream).await {
                        tracing::error!("Connection error: {}", e);
                    }
                }
                Err(e) => {
                    tracing::error!("Accept error: {}", e);
                }
            }
        }

        tracing::info!("Daemon shutdown complete");
        Ok(())
    }

    /// Get the current daemon status.
    pub async fn get_status(&self) -> Result<ipc::DaemonStatus> {
        let pool = self.pool.lock().await;
        Ok(ipc::DaemonStatus {
            pool_size: 0, // TODO: get actual pool size from pool
            max_size: 10, // TODO: get actual max size from pool
            running: self.running.load(std::sync::atomic::Ordering::SeqCst),
        })
    }

    /// Shutdown the daemon gracefully.
    pub async fn shutdown(&self) -> Result<ipc::ShutdownResult> {
        tracing::info!("Shutdown requested");
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
        Ok(ipc::ShutdownResult {
            success: true,
            message: "Daemon shutdown initiated".to_string(),
        })
    }

    async fn handle_connection(&self, stream: tokio::net::UnixStream) -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await?;

        // Parse the JSON to check the cmd field
        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&buf) {
            let cmd = json.get("cmd")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            match cmd {
                "status" => {
                    let status = self.get_status().await?;
                    let response = serde_json::to_vec(&status)?;
                    stream.write_all(&response).await?;
                    return Ok(());
                }
                "shutdown" => {
                    let result = self.shutdown().await?;
                    let response = serde_json::to_vec(&result)?;
                    stream.write_all(&response).await?;
                    return Ok(());
                }
                _ => {
                    // Try to parse as ExecRequest
                    if let Ok(request) = serde_json::from_slice::<ipc::ExecRequest>(&buf) {
                        let result = self.execute_request(&request).await?;
                        let response = serde_json::to_vec(&result)?;
                        stream.write_all(&response).await?;
                        return Ok(());
                    }
                }
            }
        }

        Err(anyhow::anyhow!("Invalid request format"))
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
