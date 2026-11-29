
use std::io;
use std::process::Command;

use crate::system::window::ActiveWindowInfo;

pub(crate) fn parse_wlrctl_line(stdout: &str) -> Option<ActiveWindowInfo> {
    let line = stdout.lines().next()?;
    let (app_id, title) = line.split_once(':')?;
    let app_id = app_id.trim().to_string();
    let title = title.trim().to_string();
    if app_id.is_empty() && title.is_empty() {
        return None;
    }
    Some(ActiveWindowInfo {
        app_id,
        title,
        process_id: None,
    })
}

pub(super) fn probe_wlrctl() -> io::Result<Option<ActiveWindowInfo>> {
    let output = Command::new("wlrctl")
        .args(["window", "list", "state:focused"])
        .output()?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(parse_wlrctl_line(&String::from_utf8_lossy(&output.stdout)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ProbeResult {
    Snapshot(Option<ActiveWindowInfo>),
    Unavailable,
}
