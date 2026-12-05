use super::{UptimeInfo, UptimeReader};
use std::fs;

const OS_RELEASE_PATH: &str = "/etc/os-release";
const KERNEL_RELEASE_PATH: &str = "/proc/sys/kernel/osrelease";
const OS_RELEASE_FALLBACK: &str = "BabyDra Linux";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostInfo {
    pub os_name: String,
    pub desktop: String,
    pub version: String,
    pub kernel: String,
    pub uptime: UptimeInfo,
}

#[derive(Debug, Default, Clone)]
pub struct HostInfoReader;

impl HostInfoReader {
    pub fn new() -> Self {
        Self
    }

    pub fn read(&self) -> HostInfo {
        let os_release = fs::read_to_string(OS_RELEASE_PATH).ok();
        let uptime = UptimeReader::new().read();
        HostInfo {
            os_name: read_os_name(os_release.as_deref()),
            desktop: read_desktop_name(),
            version: read_version(os_release.as_deref()),
            kernel: read_kernel_release(),
            uptime,
        }
    }
}

fn read_desktop_name() -> String {
    std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("XDG_SESSION_DESKTOP"))
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "Unknown".to_owned())
}

fn read_os_name(content: Option<&str>) -> String {
    os_release_field(content, "PRETTY_NAME")
        .or_else(|| os_release_field(content, "NAME"))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| OS_RELEASE_FALLBACK.to_owned())
}

fn read_version(content: Option<&str>) -> String {
    let Some(value) = os_release_field(content, "VERSION_ID").filter(|value| !value.is_empty())
    else {
        return String::new();
    };

    if value.starts_with('v') {
        value
    } else {
        format!("v{value}")
    }
}

fn os_release_field(content: Option<&str>, key: &str) -> Option<String> {
    let content = content?;
    let prefix = format!("{key}=");
    content
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .map(|value| value.trim().trim_matches(['\"', '\'']).to_owned())
}

fn read_kernel_release() -> String {
    fs::read_to_string(KERNEL_RELEASE_PATH)
        .map(|value| value.trim().to_owned())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Unknown".to_owned())
}
