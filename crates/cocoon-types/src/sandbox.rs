#[derive(Debug, Clone)]
pub struct SandboxInfo {
    pub sandbox_id: String,
    pub worker_pid: Option<u32>,
}
