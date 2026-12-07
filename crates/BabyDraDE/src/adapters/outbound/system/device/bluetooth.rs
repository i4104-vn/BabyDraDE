use crate::domain::island::ConnectedDevice;
use std::process::Command;

pub fn connected_devices() -> Vec<ConnectedDevice> {
    let Ok(output) = Command::new("bluetoothctl")
        .args(["devices", "Connected"])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            if parts.next()? != "Device" {
                return None;
            }
            let mac = parts.next()?.to_string();
            let name = parts.collect::<Vec<_>>().join(" ");
            (!name.is_empty()).then(|| ConnectedDevice::new(mac, name, None))
        })
        .collect()
}

pub fn enabled() -> bool {
    Command::new("bluetoothctl")
        .arg("show")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).contains("Powered: yes"))
        .unwrap_or(false)
}

pub fn set_enabled(enabled: bool) {
    let argument = if enabled { "on" } else { "off" };
    let _ = Command::new("bluetoothctl")
        .args(["power", argument])
        .output();
}
