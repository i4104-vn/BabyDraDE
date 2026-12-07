use common::constants::island::LOW_BATTERY_PERCENTAGE;
pub use common::enums::BatteryNotice;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BatteryReading {
    percentage: u8,
    charging: bool,
    status: String,
    power_watts: Option<f32>,
    energy_now_wh: Option<f32>,
    energy_full_wh: Option<f32>,
}

impl BatteryReading {
    pub fn new(percentage: u8, charging: bool) -> Self {
        Self {
            percentage: percentage.min(100),
            charging,
            status: if charging { "Charging" } else { "Discharging" }.to_string(),
            power_watts: None,
            energy_now_wh: None,
            energy_full_wh: None,
        }
    }

    pub fn with_details(
        percentage: u8,
        charging: bool,
        status: impl Into<String>,
        power_watts: Option<f32>,
        energy_now_wh: Option<f32>,
        energy_full_wh: Option<f32>,
    ) -> Self {
        Self {
            percentage: percentage.min(100),
            charging,
            status: status.into(),
            power_watts,
            energy_now_wh,
            energy_full_wh,
        }
    }

    pub fn percentage(&self) -> u8 {
        self.percentage
    }

    pub fn is_charging(&self) -> bool {
        self.charging
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn power_watts(&self) -> Option<f32> {
        self.power_watts
    }

    pub fn energy_now_wh(&self) -> Option<f32> {
        self.energy_now_wh
    }

    pub fn energy_full_wh(&self) -> Option<f32> {
        self.energy_full_wh
    }

    pub fn is_low(&self) -> bool {
        self.percentage <= LOW_BATTERY_PERCENTAGE
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BatteryWatch {
    powered: bool,
    low_warned: bool,
    initialized: bool,
}

impl BatteryWatch {
    pub fn new(initial: Option<BatteryReading>, ac_online: bool) -> Self {
        let powered = initial
            .as_ref()
            .is_some_and(|reading| reading.is_charging() || ac_online);
        Self {
            powered,
            low_warned: initial
                .as_ref()
                .is_some_and(|reading| reading.is_low() && !ac_online),
            initialized: false,
        }
    }

    pub fn observe(&mut self, reading: BatteryReading, ac_online: bool) -> Option<BatteryNotice> {
        let powered = reading.is_charging() || ac_online;

        if !self.initialized {
            self.initialized = true;
            self.powered = powered;
            self.low_warned = reading.is_low() && !powered;
            return None;
        }

        let notice = if !self.powered && powered {
            self.low_warned = false;
            Some(BatteryNotice::ChargingStarted)
        } else if !powered && reading.is_low() && !self.low_warned {
            self.low_warned = true;
            Some(BatteryNotice::LowBattery)
        } else {
            if powered || !reading.is_low() {
                self.low_warned = false;
            }
            self.powered = powered;
            return None;
        };

        self.powered = powered;
        notice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_reading_only_initializes_the_watch() {
        let mut watch = BatteryWatch::default();

        assert_eq!(watch.observe(BatteryReading::new(80, false), false), None);
        assert_eq!(watch.observe(BatteryReading::new(79, false), false), None);
    }

    #[test]
    fn plugging_in_announces_charging() {
        let mut watch = BatteryWatch::default();
        watch.observe(BatteryReading::new(50, false), false);

        assert_eq!(
            watch.observe(BatteryReading::new(50, true), false),
            Some(BatteryNotice::ChargingStarted)
        );
    }

    #[test]
    fn low_battery_is_announced_once() {
        let mut watch = BatteryWatch::default();
        watch.observe(BatteryReading::new(30, false), false);

        assert_eq!(
            watch.observe(BatteryReading::new(20, false), false),
            Some(BatteryNotice::LowBattery)
        );
        assert_eq!(watch.observe(BatteryReading::new(18, false), false), None);
    }

    #[test]
    fn ac_power_counts_as_powered() {
        let mut watch = BatteryWatch::new(Some(BatteryReading::new(10, false)), true);

        assert_eq!(watch.observe(BatteryReading::new(10, false), true), None);
    }
}
