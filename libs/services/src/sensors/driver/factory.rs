use super::selection::DriverEntry;
use super::{DriverManager, DriverSelection, RotationDriver};
use crate::sensors::drivers;

#[derive(Debug, Default)]
pub struct DriverFactory {
    entries: Vec<DriverEntry>,
}

impl DriverFactory {
    pub fn with_builtins() -> Self {
        Self::default().register(
            "sensor-proxy",
            &[
                "proxy",
                "dbus",
                "iio-sensor-proxy",
                "gaokun3",
                "gaokun",
                "ssc",
                "slpi",
                "iio",
                "sysfs",
                "accelerometer",
                "evdev",
                "input",
                "event",
            ],
            drivers::sensor_proxy::SensorProxyDriver::probe,
        )
    }

    pub fn register(
        mut self,
        name: &'static str,
        aliases: &'static [&'static str],
        probe: fn() -> Option<Box<dyn RotationDriver>>,
    ) -> Self {
        self.entries.push(DriverEntry {
            name,
            aliases,
            probe,
        });
        self
    }

    pub fn create(&self, selection: DriverSelection) -> DriverManager {
        let entries = match selection {
            DriverSelection::Auto => self.entries.clone(),
            DriverSelection::Named(name) => {
                let matched: Vec<_> = self
                    .entries
                    .iter()
                    .filter(|entry| entry.matches(&name))
                    .copied()
                    .collect();
                if matched.is_empty() {
                    tracing::warn!(driver = %name, "unknown auto-rotate driver; probing all");
                    self.entries.clone()
                } else {
                    matched
                }
            }
        };
        let mut manager = DriverManager {
            entries,
            active: None,
            driver: None,
            failures: 0,
        };
        manager.activate_from(0);
        manager
    }
}
