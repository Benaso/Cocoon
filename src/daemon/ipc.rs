#[cfg(target_os = "linux")]
use anyhow::{Context, Result};
#[cfg(target_os = "linux")]
use serde::{Deserialize, Serialize};
#[cfg(target_os = "linux")]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::time::Duration;
#[cfg(target_os = "linux")]
use tokio::io::{AsyncReadExt, AsyncWriteExt};
#[cfg(target_os = "linux")]
use tokio::net::UnixStream;
#[cfg(target_os = "linux")]
use tokio::time::timeout;

/// Request structure for executing a command via the daemon IPC interface.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecRequest {
    /// The command to execute.
    pub cmd: String,
    /// Unique identifier for this execution request.
    pub id: String,
    /// The script or command to run.
    pub script: String,
    /// Additional arguments for the script.
    pub args: Vec<String>,
    /// The preset configuration to use.
    pub preset: String,
    /// Path to the Python interpreter.
    pub python_path: String,
}

/// Result structure returned from executing a command via the daemon IPC interface.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecResult {
    /// The command that was executed.
    pub cmd: String,
    /// The unique identifier matching the request.
    pub id: String,
    /// The exit code of the executed process.
    pub exit_code: i32,
    /// Standard output from the execution.
    pub stdout: String,
    /// Standard error output from the execution.
    pub stderr: String,
    /// Time taken to execute the command in milliseconds.
    pub execution_time_ms: u64,
}

/// Status response from the daemon.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonStatus {
    /// Current pool size (active sandboxes).
    pub pool_size: usize,
    /// Maximum pool size.
    pub max_size: usize,
    /// Whether the daemon is running.
    pub running: bool,
}

/// Shutdown response from the daemon.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShutdownResult {
    /// Whether shutdown was successful.
    pub success: bool,
    /// Message describing the result.
    pub message: String,
}

/// Client for communicating with the daemon via Unix socket IPC.
/// Use [IpcClient::new] to create an instance and [IpcClient::send_request]
/// to send execution requests.
#[cfg(target_os = "linux")]
pub struct IpcClient {
    socket_path: PathBuf,
}

#[cfg(target_os = "linux")]
impl IpcClient {
    /// Creates a new IPC client for the given socket path.
    pub fn new(socket_path: &str) -> Self {
        Self {
            socket_path: PathBuf::from(socket_path),
        }
    }

    /// Sends an execution request to the daemon and waits for the result.
    ///
    /// Uses a 30-second timeout for both sending the request and reading
    /// the response to prevent hanging if the daemon is unresponsive.
    pub async fn send_request(&self, request: &ExecRequest) -> Result<ExecResult> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .await
            .context("Failed to connect to daemon")?;

        let data = serde_json::to_vec(request).context("Failed to serialize request")?;

        timeout(Duration::from_secs(30), stream.write_all(&data))
            .await
            .context("Timeout sending request")?
            .context("Failed to send request")?;

        let mut buf = Vec::new();
        timeout(Duration::from_secs(30), stream.read_to_end(&mut buf))
            .await
            .context("Timeout reading response")?
            .context("Failed to read response")?;

        let result: ExecResult = serde_json::from_slice(&buf)
            .context("Failed to parse response")?;
        Ok(result)
    }
}
