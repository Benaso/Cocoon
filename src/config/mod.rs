use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Tiny,
    Small,
    Medium,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimit {
    pub memory_bytes: u64,
    pub cpu_ratio: f64,
    pub max_pids: u64,
}

impl Preset {
    pub fn to_resource_limit(&self) -> ResourceLimit {
        match self {
            Preset::Tiny => ResourceLimit {
                memory_bytes: 16 * 1024 * 1024,   // 16MB
                cpu_ratio: 0.25,
                max_pids: 32,
            },
            Preset::Small => ResourceLimit {
                memory_bytes: 64 * 1024 * 1024,   // 64MB
                cpu_ratio: 0.5,
                max_pids: 64,
            },
            Preset::Medium => ResourceLimit {
                memory_bytes: 256 * 1024 * 1024,  // 256MB
                cpu_ratio: 1.0,
                max_pids: 128,
            },
            Preset::Custom => ResourceLimit {
                memory_bytes: 64 * 1024 * 1024,   // default
                cpu_ratio: 0.5,
                max_pids: 64,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub preset: Preset,
    pub python_path: String,
    pub script_path: String,
    pub args: Vec<String>,
    pub workdir: Option<String>,
}