use serde::{Deserialize, Serialize};
use serde_json::Value;

// Define Task-related data structures

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskRequest {
    pub task_id: String,
    pub payload: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: String,
    pub output: Value,
}
