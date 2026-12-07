use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct StopSender(mpsc::Sender<()>);

#[derive(Debug)]
pub struct StopReceiver(mpsc::Receiver<()>);

pub fn stop_channel() -> (StopSender, StopReceiver) {
    let (sender, receiver) = mpsc::channel();
    (StopSender(sender), StopReceiver(receiver))
}

impl StopSender {
    pub fn stop(&self) {
        let _ = self.0.send(());
    }
}

impl StopReceiver {
    pub fn is_stopped(&self) -> bool {
        matches!(self.0.try_recv(), Ok(()) | Err(TryRecvError::Disconnected))
    }

    pub fn sleep_or_stop(&self, interval: Duration) -> bool {
        match self.0.recv_timeout(interval) {
            Ok(()) | Err(RecvTimeoutError::Disconnected) => true,
            Err(RecvTimeoutError::Timeout) => false,
        }
    }
}
