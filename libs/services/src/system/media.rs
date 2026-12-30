use common::constants::island::PLAYERCTL_METADATA_FORMAT;
use std::path::Path;
use std::process::Command;

pub fn control(command: &str) {
    let _ = Command::new("playerctl").arg(command).spawn();
}

pub fn metadata() -> Option<String> {
    Command::new("playerctl")
        .args(["metadata", "--format", PLAYERCTL_METADATA_FORMAT])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            let line = String::from_utf8_lossy(&output.stdout).trim().to_string();
            (!line.is_empty()).then_some(line)
        })
}

pub fn artwork(url: &str) -> Option<Vec<u8>> {
    match url.strip_prefix("file://") {
        Some(path) => std::fs::read(path).ok(),
        None if Path::new(url).is_absolute() => std::fs::read(url).ok(),
        None if url.starts_with("http") => download_artwork(url),
        None => Some(Vec::new()),
    }
}

fn download_artwork(url: &str) -> Option<Vec<u8>> {
    Command::new("curl")
        .args(["-sS", "-fL", "--max-time", "5", url])
        .output()
        .ok()
        .filter(|output| output.status.success() && !output.stdout.is_empty())
        .map(|output| output.stdout)
}
