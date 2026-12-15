use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const DRM_SYSFS_ROOT: &str = "/sys/class/drm";
const NVIDIA_VENDOR_ID: &str = "0x10de";
const GPU_SMOOTHING_ALPHA: f64 = 0.4;

#[derive(Debug, Clone, Default)]
pub struct GpuReader {
    busy_path: Option<PathBuf>,
    intel_cur_path: Option<PathBuf>,
    intel_max_path: Option<PathBuf>,
    intel_min_path: Option<PathBuf>,
    has_nvidia: bool,
    smoothed: Cell<Option<f64>>,
}

impl GpuReader {
    pub fn new() -> Self {
        let mut reader = Self::default();
        reader.detect();
        reader
    }

    pub fn read_percent(&self) -> f64 {
        let smoothed = smooth_percent(self.smoothed.get(), self.read_raw_percent());
        self.smoothed.set(Some(smoothed));
        smoothed
    }

    fn read_raw_percent(&self) -> f64 {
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
                let min = self
                    .intel_min_path
                    .as_ref()
                    .and_then(|path| read_number_file(path));
                return freq_percent(cur, min, max);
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
                        let min = dir.join("gt_min_freq_mhz");
                        if min.exists() {
                            self.intel_min_path = Some(min);
                        }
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
    read_trimmed(path).and_then(|content| parse_number(&content))
}

fn parse_number(content: &str) -> Option<f64> {
    content
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn smooth_percent(previous: Option<f64>, percent: f64) -> f64 {
    match previous {
        Some(previous) => previous + GPU_SMOOTHING_ALPHA * (percent - previous),
        None => percent,
    }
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

fn freq_percent(current_mhz: f64, min_mhz: Option<f64>, max_mhz: f64) -> f64 {
    if max_mhz <= 0.0 {
        return 0.0;
    }
    let floor = min_mhz
        .filter(|min| *min >= 0.0 && *min < max_mhz)
        .unwrap_or(0.0);
    ((current_mhz - floor) / (max_mhz - floor) * 100.0).clamp(0.0, 100.0)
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
    fn parse_number_keeps_frequency_values_unclamped() {
        assert_eq!(parse_number("350"), Some(350.0));
        assert_eq!(parse_number("1050"), Some(1050.0));
        assert_eq!(parse_number("busy"), None);
    }

    #[test]
    fn freq_percent_normalizes_between_min_and_max() {
        assert_eq!(freq_percent(350.0, Some(350.0), 1050.0), 0.0);
        assert_eq!(freq_percent(700.0, Some(350.0), 1050.0), 50.0);
        assert_eq!(freq_percent(1050.0, Some(350.0), 1050.0), 100.0);
        assert_eq!(freq_percent(200.0, Some(350.0), 1050.0), 0.0);
    }

    #[test]
    fn freq_percent_falls_back_to_ratio_without_a_valid_min() {
        assert!((freq_percent(350.0, None, 1050.0) - 100.0 / 3.0).abs() < 1e-9);
        assert!((freq_percent(350.0, Some(1050.0), 1050.0) - 100.0 / 3.0).abs() < 1e-9);
        assert_eq!(freq_percent(400.0, Some(350.0), 0.0), 0.0);
    }

    #[test]
    fn smooth_percent_keeps_the_first_reading_and_damps_spikes() {
        assert_eq!(smooth_percent(None, 80.0), 80.0);
        assert!((smooth_percent(Some(0.0), 100.0) - 40.0).abs() < 1e-9);
        assert!((smooth_percent(Some(40.0), 0.0) - 24.0).abs() < 1e-9);
    }
}
