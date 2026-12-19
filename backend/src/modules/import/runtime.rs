use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct ImportRuntime {
    running: AtomicBool,
    last_error: Mutex<Option<String>>,
}

impl ImportRuntime {
    pub fn try_start(&self) -> Option<ImportGuard<'_>> {
        self.running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| ImportGuard { runtime: self })
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub(super) fn set_error(&self, message: String) {
        *self
            .last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Some(message);
    }

    pub(super) fn clear_error(&self) {
        *self
            .last_error
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = None;
    }

    fn finish(&self) {
        self.running.store(false, Ordering::Release);
    }
}

pub struct ImportGuard<'a> {
    runtime: &'a ImportRuntime,
}

impl Drop for ImportGuard<'_> {
    fn drop(&mut self) {
        self.runtime.finish();
    }
}
