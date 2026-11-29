
use crate::sensors::{Gravity, RotationDriver};

use super::proxy::ProxyClient;

#[derive(Debug)]
pub(crate) struct SensorProxyDriver {
    client: ProxyClient,
}

impl SensorProxyDriver {
    pub(crate) fn probe() -> Option<Box<dyn RotationDriver>> {
        let mut client = ProxyClient::connect()?;
        if !client.has_accelerometer() {
            return None;
        }
        client.read()?;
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
