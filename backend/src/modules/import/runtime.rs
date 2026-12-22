use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct ImportRuntime {
    running: AtomicBool,
}

impl ImportRuntime {
    pub fn try_start(&self) -> Option<ImportGuard<'_>> {
        self.running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| ImportGuard { runtime: self })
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
