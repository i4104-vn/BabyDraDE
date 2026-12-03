use std::process::Command;

use serde::Deserialize;
use services::config::models::{DisplayMonitorSetting, MonitorOrientation};
use services::config::{load_display_config, save_display_config};
use tracing::warn;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MonitorInfo {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) refresh_rate: f64,
    pub(super) orientation: String,
    pub(super) available_resolutions: Vec<String>,
    pub(super) available_rates: Vec<f64>,
}

#[derive(Deserialize)]
struct RandrMode {
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    refresh: f64,
    #[serde(default)]
    current: bool,
    #[serde(default)]
    preferred: bool,
}

#[derive(Deserialize)]
struct RandrOutput {
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    modes: Vec<RandrMode>,
    #[serde(default)]
    transform: Option<String>,
}

fn normalized_rate(refresh: f64) -> f64 {
    let hz = if refresh > 1000.0 {
        refresh / 1000.0
    } else {
        refresh
    };
    (hz * 10.0).round() / 10.0
}

fn normalize_orientation(value: Option<&str>) -> String {
    match value.and_then(MonitorOrientation::parse) {
        Some(MonitorOrientation::Rotate90) => "left",
        Some(MonitorOrientation::Rotate180) => "inverted",
        Some(MonitorOrientation::Rotate270) => "right",
        _ => "normal",
    }
    .to_string()
}

fn wlr_orientation(value: &str) -> String {
    match MonitorOrientation::parse(value) {
        Some(MonitorOrientation::Rotate90) => "90",
        Some(MonitorOrientation::Rotate180) => "180",
        Some(MonitorOrientation::Rotate270) => "270",
        _ => "normal",
    }
    .to_string()
}

fn parse_outputs(value: &serde_json::Value) -> Vec<MonitorInfo> {
    let entries: Vec<(String, serde_json::Value)> = match value {
        serde_json::Value::Object(map) => map
            .iter()
            .map(|(key, output)| (key.clone(), output.clone()))
            .collect(),
        serde_json::Value::Array(items) => items
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, output)| (format!("output-{index}"), output))
            .collect(),
        _ => Vec::new(),
    };

    let mut monitors = Vec::with_capacity(entries.len());
    for (key, output_value) in entries {
        let Ok(mut output) = serde_json::from_value::<RandrOutput>(output_value) else {
            continue;
        };
        if output.name.is_empty() {
            output.name = key;
        }
        if output.name.is_empty() || output.modes.is_empty() {
            continue;
        }

        let current = output
            .modes
            .iter()
            .find(|mode| mode.current)
            .or_else(|| output.modes.iter().find(|mode| mode.preferred))
            .or_else(|| output.modes.first());
        let Some(current) = current else {
            continue;
        };
        if current.width == 0 || current.height == 0 {
            continue;
        }

        let mut resolutions = Vec::new();
        let mut rates = Vec::new();
        for mode in &output.modes {
            if mode.width == 0 || mode.height == 0 {
                continue;
            }
            let resolution = format!("{}x{}", mode.width, mode.height);
            if !resolutions.contains(&resolution) {
                resolutions.push(resolution);
            }
            let rate = normalized_rate(mode.refresh);
            if rate > 0.0 && !rates.contains(&rate) {
                rates.push(rate);
            }
        }

        let refresh_rate = normalized_rate(current.refresh);
        let current_resolution = format!("{}x{}", current.width, current.height);
        if !resolutions.contains(&current_resolution) {
            resolutions.push(current_resolution);
        }
        if refresh_rate > 0.0 && !rates.contains(&refresh_rate) {
            rates.push(refresh_rate);
        }

        monitors.push(MonitorInfo {
            name: output.name,
            description: output.description.unwrap_or_default(),
            width: current.width,
            height: current.height,
            refresh_rate,
            orientation: normalize_orientation(output.transform.as_deref()),
            available_resolutions: resolutions,
            available_rates: rates,
        });
    }
    monitors
}

fn config_monitors() -> Vec<MonitorInfo> {
    load_display_config()
        .monitors
        .into_iter()
        .map(|setting| MonitorInfo {
            name: setting.name,
            description: String::new(),
            width: setting.resolution_width,
            height: setting.resolution_height,
            refresh_rate: setting.refresh_rate,
            orientation: normalize_orientation(Some(&setting.orientation)),
            available_resolutions: vec![format!(
                "{}x{}",
                setting.resolution_width, setting.resolution_height
            )],
            available_rates: vec![setting.refresh_rate],
        })
        .collect()
}

pub(super) fn get_monitors() -> Vec<MonitorInfo> {
    let monitors = Command::new("wlr-randr")
        .arg("--json")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| serde_json::from_slice::<serde_json::Value>(&output.stdout).ok())
        .map(|value| parse_outputs(&value))
        .unwrap_or_default();

    if monitors.is_empty() {
        config_monitors()
    } else {
        monitors
    }
}

pub(super) fn apply_monitors(monitors: &[MonitorInfo]) -> Result<(), String> {
    for monitor in monitors {
        let mode = format!(
            "{}x{}@{:g}",
            monitor.width, monitor.height, monitor.refresh_rate
        );
        let orientation = wlr_orientation(&monitor.orientation);
        let output = Command::new("wlr-randr")
            .args([
                "--output",
                &monitor.name,
                "--mode",
                &mode,
                "--orientation",
                &orientation,
            ])
            .output()
            .map_err(|err| {
                warn!("failed to spawn wlr-randr for {}: {err}", monitor.name);
                format!("failed to apply display {}: {err}", monitor.name)
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let detail = if stderr.is_empty() {
                output.status.to_string()
            } else {
                stderr
            };
            return Err(format!(
                "failed to apply display {}: {detail}",
                monitor.name
            ));
        }
    }

    let mut config = load_display_config();
    for monitor in monitors {
        let orientation = wlr_orientation(&monitor.orientation);
        if let Some(index) = config
            .monitors
            .iter()
            .position(|setting| setting.name.eq_ignore_ascii_case(&monitor.name))
        {
            let setting = &mut config.monitors[index];
            setting.resolution_width = monitor.width;
            setting.resolution_height = monitor.height;
            setting.refresh_rate = monitor.refresh_rate;
            setting.orientation = orientation;
        } else {
            config.monitors.push(DisplayMonitorSetting {
                name: monitor.name.clone(),
                resolution_width: monitor.width,
                resolution_height: monitor.height,
                refresh_rate: monitor.refresh_rate,
                orientation,
                ..DisplayMonitorSetting::default()
            });
        }
    }
    save_display_config(&config);
    Ok(())
}
