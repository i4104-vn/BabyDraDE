use super::stop::StopReceiver;
use super::worker::{spawn_worker, WorkerHandle};
use std::io;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Default)]
pub struct WorkerRegistry {
    workers: Mutex<Vec<WorkerHandle>>,
}

impl WorkerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, worker: WorkerHandle) {
        let mut workers = self
            .workers
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        workers.retain(|worker| !worker.is_finished());
        workers.push(worker);
    }

    pub fn spawn<F>(&self, name: impl Into<String>, f: F) -> io::Result<()>
    where
        F: FnOnce(StopReceiver) + Send + 'static,
    {
        let worker = spawn_worker(name, f)?;
        self.register(worker);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.workers
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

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

pub fn registry() -> &'static WorkerRegistry {
    GLOBAL.get_or_init(WorkerRegistry::new)
}

pub fn register(worker: WorkerHandle) {
    registry().register(worker);
}

pub fn spawn_registered<F>(name: impl Into<String>, f: F) -> io::Result<()>
where
    F: FnOnce(StopReceiver) + Send + 'static,
{
    registry().spawn(name, f)
}

pub fn shutdown_all() {
    registry().shutdown_all();
}
