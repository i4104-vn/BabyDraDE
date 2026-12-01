use std::sync::{Mutex, OnceLock};

use crate::worker::WorkerHandle;

/// Owns worker handles so a process can stop them all at shutdown.
#[derive(Debug, Default)]
pub struct WorkerRegistry {
    workers: Mutex<Vec<WorkerHandle>>,
}

impl WorkerRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a worker, dropping handles of workers that already exited.
    pub fn register(&self, worker: WorkerHandle) {
        let mut workers = self
            .workers
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        workers.retain(|worker| !worker.is_finished());
        workers.push(worker);
    }

    /// Signals every worker before joining any, so a slow worker cannot delay
    /// the shutdown of the others.
    pub fn shutdown_all(&self) {
        let workers = std::mem::take(
            &mut *self
                .workers
                .lock()
                .unwrap_or_else(|error| error.into_inner()),
        );
        for worker in &workers {
            worker.signal();
        }
        for worker in workers {
            worker.join();
        }
    }
}

static GLOBAL: OnceLock<WorkerRegistry> = OnceLock::new();

/// Returns the process-wide worker registry.
pub fn registry() -> &'static WorkerRegistry {
    GLOBAL.get_or_init(WorkerRegistry::new)
}

/// Registers a worker in the process-wide registry.
pub fn register(worker: WorkerHandle) {
    registry().register(worker);
}

/// Stops and joins every worker in the process-wide registry.
pub fn shutdown_all() {
    registry().shutdown_all();
}
