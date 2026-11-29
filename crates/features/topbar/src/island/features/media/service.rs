use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::island::poller::spawn_cached_poller;

const METADATA_FORMAT: &str = "{{ status }}|//|{{ title }}|//|{{ artist }}|//|{{ playerName }}|//|{{ mpris:artUrl }}|//|{{ position }}|//|{{ mpris:length }}";

pub fn format_time(secs: f64) -> String {
    if secs <= 0.0 || secs.is_nan() || secs.is_infinite() {
        return "0:00".to_string();
    }
    let total = secs as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{}:{:02}", minutes, seconds)
    }
}

fn read_metadata() -> Option<String> {
    std::process::Command::new("playerctl")
        .args(["metadata", "--format", METADATA_FORMAT])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| {
            let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
            (!line.is_empty()).then_some(line)
        })
}

/// Polls `playerctl` metadata on a background thread and caches the latest line for the UI.
pub fn spawn_playerctl_polling() -> Rc<RefCell<Option<String>>> {
    spawn_cached_poller(
        "island-playerctl-poll",
        Duration::from_millis(1000),
        None,
        read_metadata,
    )
}

/// Runs a `playerctl` command without waiting for it to finish.
pub fn playerctl(command: &str) {
    let _ = std::process::Command::new("playerctl").arg(command).spawn();
}
