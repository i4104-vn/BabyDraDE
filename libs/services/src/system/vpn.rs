use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VpnConnection {
    pub name: String,
    pub uuid: String,
    pub vpn_type: String,
    pub active: bool,
}

pub fn is_vpn_active() -> bool {
    if let Ok(entries) = fs::read_dir("/sys/class/net") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with("tun")
                || name_str.starts_with("wg")
                || name_str.starts_with("tap")
                || name_str.starts_with("ppp")
            {
                return true;
            }
        }
    }
    false
}

pub fn list_vpn_connections() -> Vec<VpnConnection> {
    let Ok(output) = Command::new("nmcli")
        .args(["-t", "-f", "NAME,UUID,TYPE,ACTIVE", "con", "show"])
        .output()
    else {
        return Vec::new();
    };

    let mut connections = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 4 {
            continue;
        }
        let vpn_type = parts[2].trim();
        if !matches!(vpn_type, "vpn" | "wireguard") {
            continue;
        }
        connections.push(VpnConnection {
            name: parts[0].trim().to_string(),
            uuid: parts[1].trim().to_string(),
            vpn_type: vpn_type.to_string(),
            active: parts[3].trim() == "yes",
        });
    }
    connections.sort_by(|a, b| b.active.cmp(&a.active).then_with(|| a.name.cmp(&b.name)));
    connections
}

pub fn set_vpn_active(uuid: &str, active: bool) -> Result<(), String> {
    let action = if active { "up" } else { "down" };
    let output = Command::new("nmcli")
        .args(["con", action, "uuid", uuid])
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

pub fn import_vpn_profile(path: &Path) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let vpn_type = if ext == "conf" {
        "wireguard"
    } else {
        "openvpn"
    };
    let path_str = path
        .to_str()
        .ok_or_else(|| "Invalid profile path".to_string())?;
    let output = Command::new("nmcli")
        .args(["con", "import", "type", vpn_type, "file", path_str])
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

pub fn delete_vpn(uuid: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["con", "delete", "uuid", uuid])
        .output()
        .map_err(|err| format!("Failed to run nmcli: {err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
