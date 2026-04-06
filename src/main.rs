//! Cocoon CLI - Linux-only
#![cfg(target_os = "linux")]

use anyhow::{Context, Result};
use cocoon::cli::Cli;
use cocoon::daemon::Daemon;
use cocoon::daemon::ipc::{ExecRequest, IpcClient, DaemonStatus, ShutdownResult};
use std::path::PathBuf;
use uuid::Uuid;
#[cfg(target_os = "linux")]
use serde_json;

const DEFAULT_SOCKET_PATH: &str = "/run/cocoon/cocoon.sock";

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse_args();

    match cli.command {
        cocoon::cli::Commands::Daemon { pool_size } => {
            let socket_path = std::env::var("COCOON_SOCKET")
                .unwrap_or_else(|_| DEFAULT_SOCKET_PATH.to_string());
            let size = pool_size.unwrap_or(10);

            tracing::info!("Starting cocoon daemon with pool size {}", size);

            // Ensure socket directory exists
            if let Some(parent) = PathBuf::from(&socket_path).parent() {
                std::fs::create_dir_all(parent)
                    .context("Failed to create socket directory")?;
            }

            let daemon = Daemon::new(&socket_path, size);
            daemon.run().await?;
        }

        cocoon::cli::Commands::Run { python, preset, script, .. } => {
            let socket_path = std::env::var("COCOON_SOCKET")
                .unwrap_or_else(|_| DEFAULT_SOCKET_PATH.to_string());

            // Get script content
            let script_content = if let Some(ref s) = script {
                if s == "-" {
                    // Read from stdin
                    let mut input = String::new();
                    std::io::stdin().read_to_string(&mut input)?;
                    input
                } else {
                    std::fs::read_to_string(s)
                        .with_context(|| format!("Failed to read script: {}", s))?
                }
            } else {
                return Err(anyhow::anyhow!("Script path required"));
            };

            let request = ExecRequest {
                cmd: "exec".to_string(),
                id: Uuid::new_v4().to_string(),
                script: script_content,
                args: vec![],
                preset: preset.clone(),
                python_path: python.clone(),
            };

            tracing::info!("Executing script with python: {}, preset: {}", python, preset);

            let client = IpcClient::new(&socket_path);
            let result = client.send_request(&request).await
                .context("Failed to communicate with daemon")?;

            // Print output
            print!("{}", result.stdout);
            if !result.stderr.is_empty() {
                eprint!("{}", result.stderr);
            }

            // Exit with the script's exit code
            if result.exit_code != 0 {
                std::process::exit(result.exit_code);
            }
        }

        cocoon::cli::Commands::Status => {
            let socket_path = std::env::var("COCOON_SOCKET")
                .unwrap_or_else(|_| DEFAULT_SOCKET_PATH.to_string());

            let client = IpcClient::new(&socket_path);

            // Send a status request (empty JSON object)
            let request: serde_json::Value = serde_json::json!({ "cmd": "status" });

            let mut stream = tokio::net::UnixStream::connect(&socket_path)
                .await
                .context("Failed to connect to daemon")?;

            let data = serde_json::to_vec(&request)?;
            tokio::io::AsyncWriteExt::write_all(&mut stream, &data).await?;

            let mut buf = Vec::new();
            tokio::io::AsyncReadExt::read_to_end(&mut stream, &mut buf).await?;

            let status: DaemonStatus = serde_json::from_slice(&buf)
                .context("Failed to parse status response")?;

            println!("Cocoon daemon status");
            println!("  Running: {}", status.running);
            println!("  Pool size: {}/{}", status.pool_size, status.max_size);
        }

        cocoon::cli::Commands::Shutdown => {
            let socket_path = std::env::var("COCOON_SOCKET")
                .unwrap_or_else(|_| DEFAULT_SOCKET_PATH.to_string());

            let client = IpcClient::new(&socket_path);

            // Send a shutdown request (empty JSON object)
            let request: serde_json::Value = serde_json::json!({ "cmd": "shutdown" });

            let mut stream = tokio::net::UnixStream::connect(&socket_path)
                .await
                .context("Failed to connect to daemon")?;

            let data = serde_json::to_vec(&request)?;
            tokio::io::AsyncWriteExt::write_all(&mut stream, &data).await?;

            let mut buf = Vec::new();
            tokio::io::AsyncReadExt::read_to_end(&mut stream, &mut buf).await?;

            let result: ShutdownResult = serde_json::from_slice(&buf)
                .context("Failed to parse shutdown response")?;

            println!("{}", result.message);
        }
    }

    Ok(())
}
