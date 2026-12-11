use std::fs;
use std::path::PathBuf;
use std::process::Command;

const DRM_SYSFS_ROOT: &str = "/sys/class/drm";
const NVIDIA_VENDOR_ID: &str = "0x10de";

#[derive(Debug, Clone, Default)]
pub struct GpuReader {
    busy_path: Option<PathBuf>,
    intel_cur_path: Option<PathBuf>,
    intel_max_path: Option<PathBuf>,
    has_nvidia: bool,
}

impl GpuReader {
    pub fn new() -> Self {
        let mut reader = Self::default();
        reader.detect();
        reader
    }

    pub fn read_percent(&self) -> f64 {
        if let Some(path) = &self.busy_path {
            if let Some(percent) = read_percent_file(path) {
                return percent;
            }
        }

        if self.has_nvidia {
            if let Some(percent) = query_nvidia_utilization() {
                return percent;
            }
        }

        if let (Some(cur_path), Some(max_path)) = (&self.intel_cur_path, &self.intel_max_path) {
            if let (Some(cur), Some(max)) = (read_number_file(cur_path), read_number_file(max_path))
            {
                return freq_percent(cur, max);
            }
        }

        0.0
    }

    fn detect(&mut self) {
        let Ok(entries) = fs::read_dir(DRM_SYSFS_ROOT) else {
            return;
        };

        for entry in entries.flatten() {
            let device = entry.path().join("device");

            if self.busy_path.is_none() {
                let busy = device.join("gpu_busy_percent");
                if busy.exists() {
                    self.busy_path = Some(busy);
                }
            }

            if read_trimmed(&device.join("vendor")).as_deref() == Some(NVIDIA_VENDOR_ID) {
                self.has_nvidia = true;
            }

            if self.intel_cur_path.is_none() {
                for dir in [device.clone(), entry.path()] {
                    let cur = intel_current_freq_path(&dir);
                    let max = dir.join("gt_max_freq_mhz");
                    if cur.is_some() && max.exists() {
                        self.intel_cur_path = cur;
                        self.intel_max_path = Some(max);
                        break;
                    }
                }
            }
        }
    }
}

fn intel_current_freq_path(device: &std::path::Path) -> Option<PathBuf> {
    let actual = device.join("gt_act_freq_mhz");
    if actual.exists() {
        return Some(actual);
    }
    let current = device.join("gt_cur_freq_mhz");
    current.exists().then_some(current)
}

fn read_trimmed(path: &std::path::Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|content| content.trim().to_string())
}

fn read_number_file(path: &std::path::Path) -> Option<f64> {
    read_trimmed(path).and_then(|content| parse_percent(&content))
}

fn read_percent_file(path: &std::path::Path) -> Option<f64> {
    read_trimmed(path).and_then(|content| parse_percent(&content))
}

fn parse_percent(content: &str) -> Option<f64> {
    content
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(|value| value.clamp(0.0, 100.0))
}

fn freq_percent(current_mhz: f64, max_mhz: f64) -> f64 {
    if max_mhz <= 0.0 {
        return 0.0;
    }
    (current_mhz / max_mhz * 100.0).clamp(0.0, 100.0)
}

fn query_nvidia_utilization() -> Option<f64> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().next().and_then(parse_percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_percent_clamps_to_the_valid_range() {
        assert_eq!(parse_percent("42"), Some(42.0));
        assert_eq!(parse_percent(" 7\n"), Some(7.0));
        assert_eq!(parse_percent("150"), Some(100.0));
        assert_eq!(parse_percent("-3"), Some(0.0));
        assert_eq!(parse_percent("busy"), None);
    }

    #[test]
    fn freq_percent_is_the_frequency_ratio() {
        assert!((freq_percent(350.0, 1050.0) - 100.0 / 3.0).abs() < 1e-9);
        assert_eq!(freq_percent(1050.0, 1050.0), 100.0);
        assert_eq!(freq_percent(400.0, 0.0), 0.0);
    }
}
