use serde_json::json;
use cocoon_protocol::worker::WorkerMessage;

pub fn build_demo_task() -> WorkerMessage {
    WorkerMessage::RunTask {
        task_id: "task-1".to_string(),
        payload: json!({
            "message": "hello from daemon via pool"
        }),
    }
}
