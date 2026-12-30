use crate::domain::island::ConnectedDevice;
use common::constants::island::{BLUETOOTH_COMMAND_POLL_INTERVAL, BLUETOOTH_COMMAND_TIMEOUT};
use common::enums::BluetoothPowerState;
use common::threading;
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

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

pub fn connected_devices() -> Vec<ConnectedDevice> {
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
            (!name.is_empty()).then(|| ConnectedDevice::new(mac, name, None))
        })
        .collect()
}

pub fn enabled() -> bool {
    output_with_timeout("bluetoothctl", &["show"], BLUETOOTH_COMMAND_TIMEOUT)
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).contains("Powered: yes"))
}

pub fn set_enabled(state: BluetoothPowerState) {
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
