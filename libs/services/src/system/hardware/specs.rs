use common::constants::tools::{CPUINFO_PATH, DRM_PATH, UNKNOWN_LABEL as UNKNOWN};
use std::fs;
use std::path::Path;

pub fn read_cpu_model() -> String {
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

pub fn read_max_cpu_frequency() -> Option<(f64, String)> {
    let mut max_freq = 0.0;
    if let Ok(entries) = fs::read_dir("/sys/devices/system/cpu") {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("cpu") && name[3..].chars().all(|c| c.is_ascii_digit()) {
                    let freq_path = path.join("cpufreq/scaling_cur_freq");
                    if let Ok(content) = fs::read_to_string(&freq_path) {
                        if let Ok(khz) = content.trim().parse::<f64>() {
                            let ghz = khz / 1_000_000.0;
                            if ghz > max_freq {
                                max_freq = ghz;
                            }
                        }
                    }
                }
            }
        }
    }
    if max_freq > 0.0 {
        Some((max_freq, format!("{max_freq:.2} GHz")))
    } else {
        None
    }
}

pub fn read_hex_id(path: &Path) -> Option<u32> {
    let content = fs::read_to_string(path).ok()?;
    let text = content.trim();
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u32::from_str_radix(digits, 16).ok()
}

pub fn vendor_name(vendor: u32) -> &'static str {
    match vendor {
        0x8086 => "Intel Corporation",
        0x1002 => "AMD",
        0x10de => "NVIDIA",
        0x13b5 => "ARM",
        0x1af4 => "Red Hat",
        _ => UNKNOWN,
    }
}

pub fn device_name(device: u32) -> Option<&'static str> {
    match device {
        0x3e92 => Some("CoffeeLake-S GT2 [UHD Graphics 630]"),
        0x9bc4 => Some("Iris Xe Graphics"),
        0x7d55 => Some("Radeon Vega 8 Graphics"),
        _ => None,
    }
}

pub fn read_graphics() -> String {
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
