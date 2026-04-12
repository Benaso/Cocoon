use serde::{Deserialize, Serialize};
use serde_json::Value;

// Definition: WorkerMessage

#[derive(Debug, Serialize, Deserialize)]
pub enum WorkerMessage {
    Register {
        sandbox_id: String,
    },
    RunTask {
        task_id: String,
        payload: Value,
    },
    Result {
        task_id: String,
        output: Value,
    },
}
