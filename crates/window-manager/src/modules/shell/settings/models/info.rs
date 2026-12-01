use std::fs;
use std::path::Path;

use services::system::{MemoryReader, UptimeReader};

const OS_RELEASE_PATH: &str = "/etc/os-release";
const CPUINFO_PATH: &str = "/proc/cpuinfo";
const DRM_PATH: &str = "/sys/class/drm";
const OS_RELEASE_FALLBACK: &str = "BabyDra Linux";
const UNKNOWN: &str = "Unknown";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SystemInfo {
    pub(crate) os_name: String,
    pub(crate) version: String,
    pub(crate) kernel: String,
    pub(crate) hostname: String,
    pub(crate) uptime: String,
    pub(crate) cpu_model: String,
    pub(crate) memory: String,
    pub(crate) graphics: String,
    pub(crate) architecture: String,
}

impl SystemInfo {
    pub(crate) fn read() -> Self {
        let os_release = fs::read_to_string(OS_RELEASE_PATH).ok();
        let uptime = UptimeReader::new().read();
        let total_bytes = MemoryReader::new().read().total_bytes;

        Self {
            os_name: read_os_name(os_release.as_deref()),
            version: read_version(os_release.as_deref()),
            kernel: read_kernel(),
            hostname: uptime.hostname,
            uptime: uptime.formatted,
            cpu_model: read_cpu_model(),
            memory: format_memory(total_bytes),
            graphics: read_graphics(),
            architecture: std::env::consts::ARCH.to_string(),
        }
    }
}

fn strip_quotes(value: &str) -> String {
    let trimmed = value.trim();
    trimmed
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

fn os_release_field(content: Option<&str>, key: &str) -> Option<String> {
    let content = content?;
    let prefix = format!("{key}=");
    for line in content.lines() {
        if let Some(value) = line.strip_prefix(prefix.as_str()) {
            return Some(strip_quotes(value));
        }
    }
    None
}

fn read_os_name(content: Option<&str>) -> String {
    os_release_field(content, "PRETTY_NAME")
        .or_else(|| os_release_field(content, "NAME"))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| OS_RELEASE_FALLBACK.to_string())
}

fn read_version(content: Option<&str>) -> String {
    let Some(value) = os_release_field(content, "VERSION_ID").filter(|v| !v.is_empty()) else {
        return String::new();
    };
    if value.starts_with('v') {
        value
    } else {
        format!("v{value}")
    }
}

fn read_kernel() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|value| value.trim().to_string())
        .unwrap_or_default()
}

fn read_cpu_model() -> String {
    let content = match fs::read_to_string(CPUINFO_PATH) {
        Ok(content) => content,
        Err(_) => return UNKNOWN.to_string(),
    };
    for line in content.lines() {
        if let Some((key, value)) = line.split_once(':') {
            if key.trim() == "model name" {
                let model = value.trim();
                if !model.is_empty() {
                    return model.to_string();
                }
            }
        }
    }
    UNKNOWN.to_string()
}

fn format_memory(total_bytes: u64) -> String {
    let gib = total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    format!("{gib:.1} GB")
}

fn read_hex_id(path: &Path) -> Option<u32> {
    let content = fs::read_to_string(path).ok()?;
    let text = content.trim();
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u32::from_str_radix(digits, 16).ok()
}

fn vendor_name(vendor: u32) -> &'static str {
    match vendor {
        0x8086 => "Intel Corporation",
        0x1002 => "AMD",
        0x10de => "NVIDIA",
        0x13b5 => "ARM",
        0x1af4 => "Red Hat",
        _ => UNKNOWN,
    }
}

fn device_name(device: u32) -> Option<&'static str> {
    match device {
        0x3e92 => Some("CoffeeLake-S GT2 [UHD Graphics 630]"),
        0x9bc4 => Some("Iris Xe Graphics"),
        0x7d55 => Some("Radeon Vega 8 Graphics"),
        _ => None,
    }
}

fn read_graphics() -> String {
    let entries = match fs::read_dir(DRM_PATH) {
        Ok(entries) => entries,
        Err(_) => return UNKNOWN.to_string(),
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if !name.starts_with("card") {
            continue;
        }
        let path = entry.path();
        let vendor = read_hex_id(&path.join("device/vendor"));
        let device = read_hex_id(&path.join("device/device"));
        if let (Some(vendor), Some(device)) = (vendor, device) {
            let vendor_label = vendor_name(vendor);
            return match device_name(device) {
                Some(name) => name.to_string(),
                None => format!("{vendor_label} (Device 0x{device:04X})"),
            };
        }
    }
    UNKNOWN.to_string()
}
