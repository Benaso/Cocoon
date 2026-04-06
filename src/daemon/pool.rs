use anyhow::Result;
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct SandboxPool {
    pool: Arc<Mutex<VecDeque<u64>>>,  // 可用沙箱进程队列
    max_size: usize,
}

impl SandboxPool {
    pub fn new(max_size: usize) -> Self {
        Self {
            pool: Arc::new(Mutex::new(VecDeque::new())),
            max_size,
        }
    }

    /// 获取一个沙箱进程
    pub async fn acquire(&self) -> Result<u64> {
        let mut pool = self.pool.lock().await;

        if let Some(pid) = pool.pop_front() {
            return Ok(pid);
        }

        // 池为空，创建新的
        // 实际实现中，这里会 fork 新进程
        // 简化：返回 0 作为占位
        Ok(0)
    }

    /// 归还沙箱进程到池中
    pub async fn release(&self, pid: u64) {
        let mut pool = self.pool.lock().await;
        if pool.len() < self.max_size {
            pool.push_back(pid);
        }
    }

    /// 关闭所有沙箱
    pub async fn shutdown(&self) {
        let mut pool = self.pool.lock().await;
        pool.clear();
    }
}