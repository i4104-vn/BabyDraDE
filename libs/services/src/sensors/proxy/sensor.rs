use crate::sensors::{Gravity, RotationDriver};

use super::client::ProxyClient;

#[derive(Debug)]
pub(crate) struct SensorProxyDriver {
    client: ProxyClient,
}

impl SensorProxyDriver {
    pub(crate) fn probe() -> Option<Box<dyn RotationDriver>> {
        let client = ProxyClient::connect()?;
        if !client.has_accelerometer() {
            tracing::warn!("iio-sensor-proxy has no accelerometer; auto-rotate unavailable");
            return None;
        }
        Some(Box::new(Self { client }))
    }
}

impl RotationDriver for SensorProxyDriver {
    fn name(&self) -> &str {
        "sensor-proxy"
    }

    fn read(&mut self) -> Option<Gravity> {
        self.client.read()
    }
}
