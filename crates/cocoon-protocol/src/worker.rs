use serde::{Deserialize, Serialize};
use serde_json::Value;

// Definition: WorkerMessage

#[derive(Debug, Serialize, Deserialize)]
pub enum WorkerMessage {
    Register {
        sandbox_id: String,
    },
    Result {
        task_id: String,
        output: Value,
    },
}
