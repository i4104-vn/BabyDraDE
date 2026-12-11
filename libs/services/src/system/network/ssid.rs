use std::process::Command;

pub(super) fn sanitize_ssid(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(trimmed);
    let cleaned: String = unquoted.chars().filter(|c| !c.is_control()).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

pub(super) fn parse_nmcli_active_ssid(output: &str) -> Option<String> {
    for line in output.lines() {
        let mut fields = line.splitn(2, ':');
        let Some(active) = fields.next() else {
            continue;
        };
        if active.trim() != "yes" {
            continue;
        }
        let Some(ssid) = fields.next() else {
            continue;
        };
        if let Some(ssid) = sanitize_ssid(&ssid.replace("\\:", ":")) {
            return Some(ssid);
        }
    }
    None
}

pub(super) fn wifi_ssid() -> Option<String> {
    let output = Command::new("nmcli")
        .env("LC_ALL", "C")
        .args(["-t", "-f", "active,ssid", "dev", "wifi"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_nmcli_active_ssid(&String::from_utf8_lossy(&output.stdout))
}
