use std::time::Duration;

use crate::sensors::Gravity;

pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(250);

pub trait RotationDriver: Send + std::fmt::Debug {
    fn name(&self) -> &str;

    fn read(&mut self) -> Option<Gravity>;

    fn poll_interval(&self) -> Duration {
        DEFAULT_POLL_INTERVAL
    }
}
