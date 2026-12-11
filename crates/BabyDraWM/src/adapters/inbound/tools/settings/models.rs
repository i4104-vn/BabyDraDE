use services::system::{HostInfoReader, MemoryReader};
use std::fs;
use std::path::Path;

const CPUINFO_PATH: &str = "/proc/cpuinfo";
const DRM_PATH: &str = "/sys/class/drm";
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
        let host = HostInfoReader::new().read();
        let total_bytes = MemoryReader::new().read().total_bytes;

        Self {
            os_name: host.os_name,
            version: host.version,
            kernel: host.kernel,
            hostname: host.uptime.hostname,
            uptime: host.uptime.formatted,
            cpu_model: read_cpu_model(),
            memory: format_memory(total_bytes),
            graphics: read_graphics(),
            architecture: std::env::consts::ARCH.to_string(),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_names_cover_known_pci_vendors() {
        assert_eq!(vendor_name(0x8086), "Intel Corporation");
        assert_eq!(vendor_name(0x1002), "AMD");
        assert_eq!(vendor_name(0x10de), "NVIDIA");
        assert_eq!(vendor_name(0x9999), UNKNOWN);
    }

    #[test]
    fn device_names_cover_known_gpus_only() {
        assert_eq!(
            device_name(0x3e92),
            Some("CoffeeLake-S GT2 [UHD Graphics 630]")
        );
        assert_eq!(device_name(0x0000), None);
    }

    #[test]
    fn format_memory_renders_gibibytes_with_one_decimal() {
        assert_eq!(format_memory(0), "0.0 GB");
        assert_eq!(format_memory(1_610_612_736), "1.5 GB");
        assert_eq!(format_memory(8_589_934_592), "8.0 GB");
    }

    #[test]
    fn read_hex_id_parses_prefixed_and_bare_ids() {
        let path = std::env::temp_dir().join(format!("babydra-test-hex-id-{}", std::process::id()));
        std::fs::write(&path, "0x10DE\n").unwrap();
        assert_eq!(read_hex_id(&path), Some(0x10de));
        std::fs::write(&path, "8086").unwrap();
        assert_eq!(read_hex_id(&path), Some(0x8086));
        let _ = std::fs::remove_file(&path);
        assert_eq!(read_hex_id(&path), None);
    }
}
