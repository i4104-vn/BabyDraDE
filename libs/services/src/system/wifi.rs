use std::collections::HashSet;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u8,
    pub security: String,
    pub active: bool,
    pub saved: bool,
}

pub fn get_wifi_enabled() -> bool {
    Command::new("nmcli")
        .env("LC_ALL", "C")
        .args(["radio", "wifi"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .eq_ignore_ascii_case("enabled")
        })
        .unwrap_or(false)
}

pub fn set_wifi_enabled(enabled: bool) -> Result<(), String> {
    let state = if enabled { "on" } else { "off" };
    let output = Command::new("nmcli")
        .env("LC_ALL", "C")
        .args(["radio", "wifi", state])
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

fn saved_wifi_ssids() -> HashSet<String> {
    let mut saved = HashSet::new();
    let Ok(output) = Command::new("nmcli")
        .env("LC_ALL", "C")
        .args(["-t", "-f", "NAME,TYPE", "con", "show"])
        .output()
    else {
        return saved;
    };
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some((name, kind)) = line.rsplit_once(':') {
            if kind.contains("wireless") {
                saved.insert(name.to_string());
            }
        }
    }
    saved
}

pub fn scan_wifi_networks() -> Vec<WifiNetwork> {
    if !get_wifi_enabled() {
        return Vec::new();
    }
    let saved_set = saved_wifi_ssids();
    let Ok(output) = Command::new("nmcli")
        .env("LC_ALL", "C")
        .args([
            "-t",
            "-f",
            "IN-USE,SSID,SIGNAL,SECURITY",
            "dev",
            "wifi",
            "list",
        ])
        .output()
    else {
        return Vec::new();
    };

    let mut seen = HashSet::new();
    let mut networks = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 4 {
            continue;
        }
        let active = parts[0].trim() == "*" || parts[0].trim().eq_ignore_ascii_case("yes");
        let ssid = parts[1].trim().to_string();
        if ssid.is_empty() || !seen.insert(ssid.clone()) {
            continue;
        }
        let signal = parts[2].trim().parse::<u8>().unwrap_or(0);
        let security = parts[3..].join(":");
        let saved = saved_set.contains(&ssid);
        networks.push(WifiNetwork {
            ssid,
            signal,
            security,
            active,
            saved,
        });
    }

    networks.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| b.saved.cmp(&a.saved))
            .then_with(|| b.signal.cmp(&a.signal))
    });
    networks
}

pub fn connect_wifi(ssid: &str, password: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new("nmcli");
    cmd.args(["dev", "wifi", "connect", ssid]);
    if let Some(pw) = password.filter(|p| !p.is_empty()) {
        cmd.args(["password", pw]);
    }
    let output = cmd
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            "Failed to connect".to_string()
        } else {
            err
        })
    }
}

pub fn disconnect_wifi(ssid: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["con", "down", "id", ssid])
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

pub fn forget_wifi(ssid: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["con", "delete", "id", ssid])
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
