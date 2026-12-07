#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedDevice {
    mac: String,
    name: String,
    battery: Option<u8>,
}

impl ConnectedDevice {
    pub fn new(mac: impl Into<String>, name: impl Into<String>, battery: Option<u8>) -> Self {
        Self {
            mac: mac.into(),
            name: name.into(),
            battery,
        }
    }

    pub fn mac(&self) -> &str {
        &self.mac
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn battery(&self) -> Option<u8> {
        self.battery
    }
}
