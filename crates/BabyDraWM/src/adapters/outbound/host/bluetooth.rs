use crate::application::ports::{BluetoothPort, BtDevice};
use common::enums::BluetoothPowerState;
use std::process::Command;

pub(crate) struct BluetoothAdapter;

impl BluetoothPort for BluetoothAdapter {
    fn enabled(&self) -> bool {
        is_bluetooth_enabled()
    }

    fn set_enabled(&self, enabled: bool) {
        let power = if enabled {
            BluetoothPowerState::Enabled
        } else {
            BluetoothPowerState::Disabled
        };
        set_bluetooth_enabled(power)
    }

    fn devices(&self) -> Vec<BtDevice> {
        get_bt_devices()
    }

    fn connect(&self, mac: &str) -> bool {
        connect_device(mac)
    }

    fn disconnect(&self, mac: &str) -> bool {
        disconnect_device(mac)
    }
}

pub(crate) fn is_bluetooth_enabled() -> bool {
    match Command::new("bluetoothctl").arg("show").output() {
        Ok(output) => String::from_utf8_lossy(&output.stdout).contains("Powered: yes"),
        Err(err) => {
            tracing::warn!("failed to query bluetooth power state: {err}");
            false
        }
    }
}

pub(crate) fn set_bluetooth_enabled(power: BluetoothPowerState) {
    let arg = match power {
        BluetoothPowerState::Enabled => "on",
        BluetoothPowerState::Disabled => "off",
    };
    if let Err(err) = Command::new("bluetoothctl").args(["power", arg]).status() {
        tracing::warn!("failed to set bluetooth power: {err}");
    }
}

pub(crate) fn get_bt_devices() -> Vec<BtDevice> {
    let mut devices: Vec<BtDevice> = match Command::new("bluetoothctl")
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
                (!name.is_empty()).then_some(BtDevice {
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

pub(crate) fn connect_device(mac: &str) -> bool {
    match Command::new("bluetoothctl").args(["connect", mac]).status() {
        Ok(status) => status.success(),
        Err(err) => {
            tracing::warn!("failed to connect bluetooth device {mac}: {err}");
            false
        }
    }
}

pub(crate) fn disconnect_device(mac: &str) -> bool {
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
