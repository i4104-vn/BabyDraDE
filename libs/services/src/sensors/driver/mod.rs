use std::time::Duration;

use super::Gravity;

mod factory;
mod manager;
mod proxy;
mod selection;
mod sensor_proxy;

#[cfg(test)]
mod tests;

pub use factory::DriverFactory;
pub use manager::DriverManager;
pub use selection::DriverSelection;

pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(250);

pub trait RotationDriver: Send + std::fmt::Debug {
    fn name(&self) -> &str;

    fn read(&mut self) -> Option<Gravity>;

    fn poll_interval(&self) -> Duration {
        DEFAULT_POLL_INTERVAL
    }
}
