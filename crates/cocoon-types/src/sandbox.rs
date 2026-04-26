use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SandboxState {
    Creating,
    Booting,
    Ready,
    Busy,
    Stopping,
    Exited,
}

#[derive(Debug, Clone)]
pub struct SandboxInfo {
    pub sandbox_id: String,
    pub profile_id: String,
    pub state: SandboxState,
    pub worker_pid: Option<u32>,
}
