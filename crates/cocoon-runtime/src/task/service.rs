use std::sync::Arc;

use anyhow::{Result, bail};
use cocoon_protocol::worker::WorkerMessage;
use cocoon_types::task::{TaskRequest, TaskResult};
use tokio::sync::Mutex;
use tokio::time::{Duration, timeout};

use crate::pool::manager::PoolManager;
use crate::worker::registry::WorkerRegistry;
use crate::worker::transport::{recv_message, send_message};

#[derive(Clone)]
pub struct TaskService {
    socket_path: String,
    pool: Arc<Mutex<PoolManager>>,
    registry: WorkerRegistry,
}

impl TaskService {
    pub fn new(
        socket_path: String,
        pool: Arc<Mutex<PoolManager>>,
        registry: WorkerRegistry,
    ) -> Self {
        Self {
            socket_path,
            pool,
            registry,
        }
    }

    pub async fn submit_task(&self, request: TaskRequest) -> Result<TaskResult> {
        let sandbox_id = {
            let mut pool = self.pool.lock().await;
            pool.acquire(&self.socket_path).await?
        };

        let result = self.dispatch_to_worker(&sandbox_id, request).await;

        {
            let mut pool = self.pool.lock().await;
            pool.release(&sandbox_id);
        }

        result
    }

    async fn dispatch_to_worker(
        &self,
        sandbox_id: &str,
        request: TaskRequest,
    ) -> Result<TaskResult> {
        let stream = self
            .registry
            .get(sandbox_id)
            .await
            .ok_or_else(|| anyhow::anyhow!("worker {} is not registered", sandbox_id))?;

        let mut locked = stream.lock().await;
        let task_id = request.task_id.clone();

        send_message(
            &mut locked,
            &WorkerMessage::RunTask {
                task_id: request.task_id.clone(),
                task_type: request.task_type,
                payload: request.payload,
                timeout_ms: request.timeout_ms,
            },
        )
        .await?;

        let response = timeout(Duration::from_millis(request.timeout_ms), async {
            loop {
                match recv_message(&mut locked).await? {
                    WorkerMessage::TaskStarted { .. } => continue,
                    WorkerMessage::TaskResult {
                        task_id,
                        output,
                        error: None,
                    } => return Ok(TaskResult::succeeded(task_id, output)),
                    WorkerMessage::TaskResult {
                        task_id,
                        error: Some(error),
                        ..
                    } => return Ok(TaskResult::failed(task_id, error)),
                    other => bail!("unexpected worker response: {:?}", other),
                }
            }
        })
        .await;

        match response {
            Ok(result) => result,
            Err(_) => Ok(TaskResult {
                task_id,
                status: cocoon_types::task::TaskStatus::TimedOut,
                output: None,
                error: Some("task timed out".to_string()),
            }),
        }
    }
}
