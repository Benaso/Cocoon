use std::collections::HashMap;
use std::sync::Arc;

use tokio::net::UnixStream;
use tokio::sync::Mutex;

pub type SharedStream = Arc<Mutex<UnixStream>>;

#[derive(Clone, Default)]
pub struct WorkerRegistry {
    inner: Arc<Mutex<HashMap<String, SharedStream>>>,
}

impl WorkerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn insert(&self, sandbox_id: String, stream: SharedStream) {
        let mut guard = self.inner.lock().await;
        guard.insert(sandbox_id, stream);
    }

    pub async fn get(&self, sandbox_id: &str) -> Option<SharedStream> {
        let guard = self.inner.lock().await;
        guard.get(sandbox_id).cloned()
    }

    pub async fn list_ids(&self) -> Vec<String> {
        let guard = self.inner.lock().await;
        guard.keys().cloned().collect()
    }

    pub async fn len(&self) -> usize {
        let guard = self.inner.lock().await;
        guard.len()
    }
}
