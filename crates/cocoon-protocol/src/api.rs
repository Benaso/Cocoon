use cocoon_types::task::{TaskRequest, TaskResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum DaemonRequest {
    SubmitTask(TaskRequest),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum DaemonResponse {
    TaskResult(TaskResult),
    Error { message: String },
}
