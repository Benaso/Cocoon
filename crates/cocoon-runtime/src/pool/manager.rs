use anyhow::Result;
use tokio::process::Child;

use crate::pool::scheduler::RoundRobinScheduler;
use crate::sandbox::process_manager::ProcessSandboxManager;

pub struct PoolManager {
    sandbox_manager: ProcessSandboxManager,
    children: Vec<Child>,
    worker_ids: Vec<String>,
    scheduler: RoundRobinScheduler,
}

impl PoolManager {
    pub fn new() -> Self {
        Self {
            sandbox_manager: ProcessSandboxManager::new(),
            children: Vec::new(),
            worker_ids: Vec::new(),
            scheduler: RoundRobinScheduler::new(),
        }
    }

    pub async fn ensure_workers(
        &mut self,
        socket_path: &str,
        count: usize,
    ) -> Result<()> {
        while self.children.len() < count {
            let sandbox_id = format!("sbx-{}", self.children.len() + 1);

            let child = self
                .sandbox_manager
                .spawn_python_worker(socket_path, &sandbox_id)
                .await?;

            self.children.push(child);
            self.worker_ids.push(sandbox_id);
        }

        Ok(())
    }

    pub fn next_worker(&mut self) -> Option<String> {
        if self.worker_ids.is_empty() {
            return None;
        }

        let idx = self.scheduler.next(self.worker_ids.len());
        Some(self.worker_ids[idx].clone())
    }

    pub fn total(&self) -> usize {
        self.worker_ids.len()
    }
}
