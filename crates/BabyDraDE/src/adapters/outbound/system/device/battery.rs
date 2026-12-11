use crate::domain::island::BatteryReading;
use services::system::hardware::BatteryReader;
use std::path::Path;

pub fn read() -> Option<BatteryReading> {
    BatteryReader::new().read().map(|info| {
        BatteryReading::with_details(
            info.capacity,
            info.is_charging,
            info.status.to_string(),
            info.power_watts,
            info.energy_now_wh,
            info.energy_full_wh,
        )
    })
}

pub fn ac_online() -> bool {
    let power_dir = Path::new("/sys/class/power_supply");
    let Ok(entries) = std::fs::read_dir(power_dir) else {
        return false;
    };

    entries.flatten().any(|entry| {
        let path = entry.path();
        let Ok(kind) = std::fs::read_to_string(path.join("type")) else {
            return false;
        };
        if kind.trim() != "Mains" && kind.trim() != "AC" {
            return false;
        }
        std::fs::read_to_string(path.join("online"))
            .map(|online| online.trim() == "1")
            .unwrap_or(false)
    })
}
