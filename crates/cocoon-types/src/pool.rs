use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolConfig {
    pub core_size: usize,
    pub max_size: usize,
}

impl PoolConfig {
    pub fn new(core_size: usize, max_size: usize) -> Self {
        Self {
            core_size,
            max_size,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolInfo {
    pub total: usize,
    pub ready: usize,
    pub busy: usize,
    pub max_size: usize,
}
