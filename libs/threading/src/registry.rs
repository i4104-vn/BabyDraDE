use std::io;
use std::sync::{Mutex, OnceLock};

use crate::stop::StopReceiver;
use crate::worker::{spawn_worker, WorkerHandle};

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

    /// Spawns a named worker and registers it with this registry.
    pub fn spawn<F>(&self, name: impl Into<String>, f: F) -> io::Result<()>
    where
        F: FnOnce(StopReceiver) + Send + 'static,
    {
        let worker = spawn_worker(name, f)?;
        self.register(worker);
        Ok(())
    }

    /// Returns the number of currently tracked workers (including finished ones not yet pruned).
    pub fn len(&self) -> usize {
        self.workers
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .len()
    }

    /// Returns `true` if no workers are currently tracked.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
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

/// Spawns a named worker and registers it in the process-wide registry.
pub fn spawn_registered<F>(name: impl Into<String>, f: F) -> io::Result<()>
where
    F: FnOnce(StopReceiver) + Send + 'static,
{
    registry().spawn(name, f)
}

/// Stops and joins every worker in the process-wide registry.
pub fn shutdown_all() {
    registry().shutdown_all();
}
