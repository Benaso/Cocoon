use anyhow::Result;
use tokio::process::{Child, Command};

pub struct ProcessSandboxManager;

impl ProcessSandboxManager {
    pub fn new() -> Self {
        Self
    }

    pub async fn spawn_python_worker(
        &self,
        socker_path: &str,
        sandbox_id: &str,
    ) -> Result<Child> {
        let child = Command::new("python")
            .arg("workers/python/worker.py")
            .env("COCOON_SOCKET", socker_path)
            .env("COCOON_SANDBOX_ID", sandbox_id)
            .spawn()?;

        Ok(child)
    }
}
