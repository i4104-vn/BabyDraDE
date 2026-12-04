use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::time::Duration;

/// Sending half of a worker stop signal.
#[derive(Debug, Clone)]
pub struct StopSender(mpsc::Sender<()>);

/// Receiving half of a worker stop signal, owned by the worker loop.
#[derive(Debug)]
pub struct StopReceiver(mpsc::Receiver<()>);

/// Creates a stop signal pair for a worker.
pub fn stop_channel() -> (StopSender, StopReceiver) {
    let (sender, receiver) = mpsc::channel();
    (StopSender(sender), StopReceiver(receiver))
}

impl StopSender {
    /// Requests a stop. Calling this more than once is harmless.
    pub fn stop(&self) {
        let _ = self.0.send(());
    }
}

impl StopReceiver {
    /// Returns `true` if a stop has been requested without blocking.
    pub fn is_stopped(&self) -> bool {
        matches!(
            self.0.try_recv(),
            Ok(()) | Err(TryRecvError::Disconnected)
        )
    }

    /// Sleeps up to `interval`, returning `true` when a stop was requested.
    ///
    /// Unlike `thread::sleep`, a stop signal wakes the worker immediately.
    pub fn sleep_or_stop(&self, interval: Duration) -> bool {
        match self.0.recv_timeout(interval) {
            Ok(()) | Err(RecvTimeoutError::Disconnected) => true,
            Err(RecvTimeoutError::Timeout) => false,
        }
    }
}
