use anyhow::Result;
use tokio::process::{Child, Command};

pub struct ProcessSandboxManager;

impl ProcessSandboxManager {
    pub fn new() -> Self {
        Self
    }

    pub async fn spawn_python_worker(
        &self,
        socket_path: &str,
        sandbox_id: &str,
    ) -> Result<Child> {
        let child = Command::new("unshare")
            .args([
                "--user",
                "--map-root-user",
                "--mount",
                "--net",
                "--pid",
                "--fork",
                "python",
                "workers/python/worker.py",
            ])
            .env("COCOON_SOCKET", socket_path)
            .env("COCOON_SANDBOX_ID", sandbox_id)
            .spawn()?;

        Ok(child)
    }
}
