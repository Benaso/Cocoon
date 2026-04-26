use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub enum WorkerMessage {
    RegisterWorker {
        sandbox_id: String,
        worker_pid: Option<u32>,
        protocol_version: u32,
    },
    RunTask {
        task_id: String,
        task_type: String,
        payload: Value,
        timeout_ms: u64,
    },
    TaskStarted {
        task_id: String,
    },
    TaskResult {
        task_id: String,
        output: Value,
        error: Option<String>,
    },
    Heartbeat {
        sandbox_id: String,
    },
    Shutdown {
        reason: Option<String>,
    },
}
