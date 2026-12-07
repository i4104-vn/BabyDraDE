use super::stop::{stop_channel, StopReceiver, StopSender};
use std::io;
use std::thread::JoinHandle;

pub fn spawn_named<F>(name: impl Into<String>, f: F) -> io::Result<JoinHandle<()>>
where
    F: FnOnce() + Send + 'static,
{
    std::thread::Builder::new().name(name.into()).spawn(f)
}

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

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn signal(&self) {
        self.stop.stop();
    }

    pub fn join(mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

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
        self.stop.stop();
    }
}

pub fn spawn_worker<F>(name: impl Into<String>, f: F) -> io::Result<WorkerHandle>
where
    F: FnOnce(StopReceiver) + Send + 'static,
{
    let name = name.into();
    let (stop, stop_rx) = stop_channel();
    let thread = spawn_named(name.clone(), move || f(stop_rx))?;
    Ok(WorkerHandle::new(name, stop, thread))
}
