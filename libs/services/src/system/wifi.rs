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

fn parse_scan_line(line: &str) -> Option<(bool, String, u8, String)> {
    let (in_use, rest) = line.split_once(':')?;
    let (ssid_and_signal, security) = rest.rsplit_once(':')?;
    let (ssid, signal) = ssid_and_signal.rsplit_once(':')?;
    let signal: u8 = signal.trim().parse().ok()?;
    let in_use = in_use.trim();
    let active = in_use == "*" || in_use.eq_ignore_ascii_case("yes");
    let ssid = ssid.replace("\\:", ":").trim().to_string();
    Some((active, ssid, signal, security.trim().to_string()))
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
        let Some((active, ssid, signal, security)) = parse_scan_line(line) else {
            continue;
        };
        if ssid.is_empty() || !seen.insert(ssid.clone()) {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::parse_scan_line;

    #[test]
    fn scan_line_parses_active_network() {
        assert_eq!(
            parse_scan_line("*:Cloud_Wi-Fi5:61:WPA2"),
            Some((true, "Cloud_Wi-Fi5".to_string(), 61, "WPA2".to_string()))
        );
    }

    #[test]
    fn scan_line_handles_colons_in_the_ssid() {
        assert_eq!(
            parse_scan_line(":Cafe\\: Wifi:5G:73:WPA1 WPA2"),
            Some((
                false,
                "Cafe: Wifi:5G".to_string(),
                73,
                "WPA1 WPA2".to_string()
            ))
        );
    }

    #[test]
    fn scan_line_handles_open_networks_without_security() {
        assert_eq!(
            parse_scan_line(":Guest Net:82:"),
            Some((false, "Guest Net".to_string(), 82, String::new()))
        );
    }

    #[test]
    fn scan_line_rejects_malformed_rows() {
        assert_eq!(parse_scan_line(""), None);
        assert_eq!(parse_scan_line("no-fields-here"), None);
        assert_eq!(parse_scan_line(":SSID:not-a-number:WPA2"), None);
    }
}
