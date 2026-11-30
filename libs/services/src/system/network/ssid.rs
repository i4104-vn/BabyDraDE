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

fn run_ssid_command<F>(program: &str, args: &[&str], parse: F) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    parse(&String::from_utf8_lossy(&output.stdout))
}

pub(super) fn parse_iwgetid_output(output: &str) -> Option<String> {
    output.lines().find_map(sanitize_ssid)
}

pub(super) fn parse_iw_link_ssid(output: &str) -> Option<String> {
    for line in output.lines() {
        let Some(value) = line.trim().strip_prefix("SSID:") else {
            continue;
        };
        if let Some(ssid) = sanitize_ssid(value) {
            return Some(ssid);
        }
    }
    None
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

pub(super) fn wifi_ssid(iface: &str) -> Option<String> {
    if let Some(ssid) = run_ssid_command("iwgetid", &["-r", iface], parse_iwgetid_output) {
        return Some(ssid);
    }
    if let Some(ssid) = run_ssid_command("iw", &["dev", iface, "link"], parse_iw_link_ssid) {
        return Some(ssid);
    }
    run_ssid_command(
        "nmcli",
        &["-t", "-f", "active,ssid", "dev", "wifi"],
        parse_nmcli_active_ssid,
    )
}
