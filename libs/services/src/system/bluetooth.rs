use common::constants::island::{BLUETOOTH_COMMAND_POLL_INTERVAL, BLUETOOTH_COMMAND_TIMEOUT};
use common::enums::BluetoothPowerState;
use common::threading;
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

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

fn output_with_timeout(program: &str, args: &[&str], timeout: Duration) -> Option<Output> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let (stdout_sender, stdout_receiver) = mpsc::channel();
    let spawned = threading::spawn_named("babydra-bluetoothctl-stdout", move || {
        let mut buffer = Vec::new();
        let _ = stdout.read_to_end(&mut buffer);
        let _ = stdout_sender.send(buffer);
    });
    if spawned.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }

    let deadline = Instant::now() + timeout;
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(BLUETOOTH_COMMAND_POLL_INTERVAL);
            }
            Ok(None) => {
                timed_out = true;
                let _ = child.kill();
                break;
            }
            Err(_) => {
                let _ = child.kill();
                break;
            }
        }
    }

    let status = child.wait().ok()?;
    let stdout = stdout_receiver.recv().unwrap_or_default();
    if timed_out {
        return None;
    }
    Some(Output {
        status,
        stdout,
        stderr: Vec::new(),
    })
}

pub fn connected_devices_with_timeout() -> Vec<(String, String)> {
    let Some(output) = output_with_timeout(
        "bluetoothctl",
        &["devices", "Connected"],
        BLUETOOTH_COMMAND_TIMEOUT,
    ) else {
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
            (!name.is_empty()).then_some((mac, name))
        })
        .collect()
}

pub fn is_enabled_with_timeout() -> bool {
    output_with_timeout("bluetoothctl", &["show"], BLUETOOTH_COMMAND_TIMEOUT)
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).contains("Powered: yes"))
}

pub fn set_enabled_with_timeout(state: BluetoothPowerState) {
    let argument = match state {
        BluetoothPowerState::Enabled => "on",
        BluetoothPowerState::Disabled => "off",
    };
    let _ = output_with_timeout(
        "bluetoothctl",
        &["power", argument],
        BLUETOOTH_COMMAND_TIMEOUT,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_out_on_hanging_command() {
        let started = Instant::now();

        let output = output_with_timeout("sleep", &["5"], Duration::from_millis(100));

        assert!(output.is_none(), "sleep should have timed out");
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "timeout took {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn collects_fast_command_output() {
        let output = output_with_timeout("echo", &["hello"], BLUETOOTH_COMMAND_TIMEOUT)
            .expect("echo should finish within the timeout");

        assert!(output.status.success(), "echo failed: {:?}", output.status);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "hello\n",
            "stdout of echo"
        );
    }
}
