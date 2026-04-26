use std::collections::{HashSet, VecDeque};

use anyhow::{Result, bail};
use cocoon_types::pool::{PoolConfig, PoolInfo};
use tokio::process::Child;

use crate::sandbox::process_manager::ProcessSandboxManager;

pub struct PoolManager {
    sandbox_manager: ProcessSandboxManager,
    config: PoolConfig,
    children: Vec<(String, Child)>,
    ready: VecDeque<String>,
    busy: HashSet<String>,
    next_id: usize,
}

impl PoolManager {
    pub fn new(config: PoolConfig) -> Self {
        Self {
            sandbox_manager: ProcessSandboxManager::new(),
            children: Vec::new(),
            config,
            ready: VecDeque::new(),
            busy: HashSet::new(),
            next_id: 1,
        }
    }

    pub async fn ensure_core_size(&mut self, socket_path: &str) -> Result<()> {
        while self.total() < self.config.core_size {
            let sandbox_id = self.spawn_worker(socket_path).await?;
            self.ready.push_back(sandbox_id);
        }

        Ok(())
    }

    pub async fn acquire(&mut self, socket_path: &str) -> Result<String> {
        if let Some(sandbox_id) = self.ready.pop_front() {
            self.busy.insert(sandbox_id.clone());
            return Ok(sandbox_id);
        }

        if self.total() < self.config.max_size {
            let sandbox_id = self.spawn_worker(socket_path).await?;
            self.busy.insert(sandbox_id.clone());
            return Ok(sandbox_id);
        }

        bail!("pool is busy")
    }

    pub fn release(&mut self, sandbox_id: &str) {
        if self.busy.remove(sandbox_id) {
            self.ready.push_back(sandbox_id.to_string());
        }
    }

    pub fn info(&self) -> PoolInfo {
        PoolInfo {
            total: self.total(),
            ready: self.ready.len(),
            busy: self.busy.len(),
            max_size: self.config.max_size,
        }
    }

    pub fn total(&self) -> usize {
        self.children.len()
    }

    async fn spawn_worker(&mut self, socket_path: &str) -> Result<String> {
        let sandbox_id = format!("sbx-{}", self.next_id);
        self.next_id += 1;

        let child = self
            .sandbox_manager
            .spawn_python_worker(socket_path, &sandbox_id)
            .await?;

        self.children.push((sandbox_id.clone(), child));
        Ok(sandbox_id)
    }
}
