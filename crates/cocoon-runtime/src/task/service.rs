use serde_json::json;
use cocoon_protocol::worker::WorkerMessage;

pub fn build_task(task_no: usize) -> WorkerMessage {
    WorkerMessage::RunTask {
        task_id: format!("task-{}", task_no),
        payload: json!({
            "task_no": task_no,
            "message": "hello from pool scheduler"
        }),
    }
}