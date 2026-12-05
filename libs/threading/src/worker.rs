use std::io;
use std::thread::JoinHandle;

use crate::stop::{stop_channel, StopReceiver, StopSender};

/// Spawns a named thread. Dropping the returned handle detaches it.
pub fn spawn_named<F>(name: impl Into<String>, f: F) -> io::Result<JoinHandle<()>>
where
    F: FnOnce() + Send + 'static,
{
    std::thread::Builder::new().name(name.into()).spawn(f)
}

/// A cooperative worker that stops on signal and is joined on shutdown.
#[must_use = "dropping a WorkerHandle immediately stops the worker"]
#[derive(Debug)]
pub struct WorkerHandle {
    name: String,
    stop: StopSender,
    thread: Option<JoinHandle<()>>,
}

impl WorkerHandle {
    fn new(name: String, stop: StopSender, thread: JoinHandle<()>) -> Self {
        Self {
            name,
            stop,
            thread: Some(thread),
        }
    }

    /// Returns the thread name, for logs.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Requests a stop without waiting for the worker.
    pub fn signal(&self) {
        self.stop.stop();
    }

    /// Waits for the worker to exit.
    pub fn join(mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    /// Requests a stop, then waits for the worker to exit.
    pub fn shutdown(self) {
        self.signal();
        self.join();
    }

    pub(crate) fn is_finished(&self) -> bool {
        self.thread
            .as_ref()
            .is_some_and(|thread| thread.is_finished())
    }
}

impl Drop for WorkerHandle {
    fn drop(&mut self) {
        // A dropped owner must not leave a worker polling forever.
        self.stop.stop();
    }
}

/// Spawns a named worker whose loop exits when `sleep_or_stop` returns true.
pub fn spawn_worker<F>(name: impl Into<String>, f: F) -> io::Result<WorkerHandle>
where
    F: FnOnce(StopReceiver) + Send + 'static,
{
    let name = name.into();
    let (stop, stop_rx) = stop_channel();
    let thread = spawn_named(name.clone(), move || f(stop_rx))?;
    Ok(WorkerHandle::new(name, stop, thread))
}
