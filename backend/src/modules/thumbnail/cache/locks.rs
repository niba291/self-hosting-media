use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard, Semaphore};

fn locks() -> &'static Mutex<HashMap<String, Arc<AsyncMutex<()>>>> {
    static LOCKS: OnceLock<Mutex<HashMap<String, Arc<AsyncMutex<()>>>>> = OnceLock::new();
    LOCKS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(super) fn lock_for(key: &str) -> Arc<AsyncMutex<()>> {
    let mut locks = locks().lock().unwrap_or_else(|err| err.into_inner());
    locks
        .entry(key.to_string())
        .or_insert_with(|| Arc::new(AsyncMutex::new(())))
        .clone()
}

pub(super) fn semaphore(limit: usize) -> Arc<Semaphore> {
    static SEMAPHORES: OnceLock<Mutex<HashMap<usize, Arc<Semaphore>>>> = OnceLock::new();
    let semaphores = SEMAPHORES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut semaphores = semaphores.lock().unwrap_or_else(|err| err.into_inner());
    semaphores
        .entry(limit.max(1))
        .or_insert_with(|| Arc::new(Semaphore::new(limit.max(1))))
        .clone()
}

pub(super) struct InFlight {
    pub(super) key: String,
    pub(super) guard: Option<OwnedMutexGuard<()>>,
}

impl Drop for InFlight {
    fn drop(&mut self) {
        drop(self.guard.take());
        let mut locks = locks().lock().unwrap_or_else(|err| err.into_inner());
        if locks
            .get(&self.key)
            .is_some_and(|entry| Arc::strong_count(entry) == 1)
        {
            locks.remove(&self.key);
        }
    }
}
