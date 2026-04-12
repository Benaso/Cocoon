use anyhow::Result;
use tokio::process::Child;

use crate::sandbox::process_manager::ProcessSandboxManager;

pub struct PoolManager {
    sandbox_manager: ProcessSandboxManager,
    children: Vec<Child>,
}

impl PoolManager {
    pub fn new() -> Self {
        Self {
            sandbox_manager: ProcessSandboxManager::new(),
            children: Vec::new(),
        }
    }

    pub async fn ensure_one_worker(&mut self, socket_path: &str) -> Result<()> {
        if self.children.is_empty() {
            let child = self
                .sandbox_manager
                .spawn_python_worker(socket_path, "sbx-1")
                .await?;
            self.children.push(child);
        }

        Ok(())
    }
}
