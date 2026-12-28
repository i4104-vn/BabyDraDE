use common::enums::BluetoothPowerState;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothDevice {
    pub mac: String,
    pub name: String,
    pub connected: bool,
}

pub fn is_enabled() -> bool {
    match Command::new("bluetoothctl").arg("show").output() {
        Ok(output) => String::from_utf8_lossy(&output.stdout).contains("Powered: yes"),
        Err(err) => {
            tracing::warn!("failed to query bluetooth power state: {err}");
            false
        }
    }
}

pub fn set_enabled(power: BluetoothPowerState) {
    let arg = match power {
        BluetoothPowerState::Enabled => "on",
        BluetoothPowerState::Disabled => "off",
    };
    if let Err(err) = Command::new("bluetoothctl").args(["power", arg]).status() {
        tracing::warn!("failed to set bluetooth power: {err}");
    }
}

pub fn devices() -> Vec<BluetoothDevice> {
    let mut devices: Vec<BluetoothDevice> = match Command::new("bluetoothctl")
        .args(["--timeout", "1", "devices"])
        .output()
    {
        Ok(output) => String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                if parts.next()? != "Device" {
                    return None;
                }
                let mac = parts.next()?.to_string();
                let name = parts.collect::<Vec<_>>().join(" ");
                (!name.is_empty()).then_some(BluetoothDevice {
                    mac,
                    name,
                    connected: false,
                })
            })
            .collect(),
        Err(err) => {
            tracing::warn!("failed to list bluetooth devices: {err}");
            Vec::new()
        }
    };

    let connected_macs: Vec<String> = match Command::new("bluetoothctl")
        .args(["--timeout", "1", "devices", "Connected"])
        .output()
    {
        Ok(output) => String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                if parts.next()? != "Device" {
                    return None;
                }
                Some(parts.next()?.to_string())
            })
            .collect(),
        Err(err) => {
            tracing::warn!("failed to list connected bluetooth devices: {err}");
            Vec::new()
        }
    };

    for device in &mut devices {
        device.connected = connected_macs.contains(&device.mac);
    }
    devices
}

pub fn connect(mac: &str) -> bool {
    match Command::new("bluetoothctl").args(["connect", mac]).status() {
        Ok(status) => status.success(),
        Err(err) => {
            tracing::warn!("failed to connect bluetooth device {mac}: {err}");
            false
        }
    }
}

pub fn disconnect(mac: &str) -> bool {
    match Command::new("bluetoothctl")
        .args(["disconnect", mac])
        .status()
    {
        Ok(status) => status.success(),
        Err(err) => {
            tracing::warn!("failed to disconnect bluetooth device {mac}: {err}");
            false
        }
    }
}
