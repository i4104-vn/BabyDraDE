use crate::config::models::{DisplayMonitorSetting, MonitorOrientation};
use crate::config::{load_display_config, save_display_config};
use common::enums::NightLightState;
use serde::Deserialize;
use std::process::Command;
use tracing::warn;

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayMonitorInfo {
    pub name: String,
    pub description: String,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: f64,
    pub orientation: String,
    pub available_resolutions: Vec<String>,
    pub available_rates: Vec<f64>,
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

fn parse_outputs(value: &serde_json::Value) -> Vec<DisplayMonitorInfo> {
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

        monitors.push(DisplayMonitorInfo {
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

fn config_monitors() -> Vec<DisplayMonitorInfo> {
    load_display_config()
        .monitors
        .into_iter()
        .map(|setting| DisplayMonitorInfo {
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

pub fn list_monitors() -> Vec<DisplayMonitorInfo> {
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

pub fn apply_monitors(monitors: &[DisplayMonitorInfo]) -> Result<(), String> {
    for monitor in monitors {
        let mode = format!(
            "{}x{}@{}",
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

pub fn is_night_light_active() -> bool {
    let process_running = |name: &str| {
        Command::new("pgrep")
            .arg("-x")
            .arg(name)
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    };
    process_running("gammastep") || process_running("wl-gammarelay")
}

pub fn set_night_light(state: NightLightState) {
    if matches!(state, NightLightState::Enabled) {
        let _ = Command::new("gammastep")
            .args(["-O", "4500", "-b", "1.0:1.0"])
            .spawn();
    } else {
        let _ = Command::new("pkill").arg("-x").arg("gammastep").status();
    }
}

pub fn select_screen_geometry() -> Option<String> {
    let output = Command::new("slurp").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let geometry = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!geometry.is_empty()).then_some(geometry)
}

pub fn display_output_names() -> Vec<String> {
    let names: Vec<String> = Command::new("xrandr")
        .arg("--query")
        .output()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter(|line| line.contains(" connected"))
                .filter_map(|line| line.split_whitespace().next().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    if names.is_empty() {
        vec!["Display 1".to_string()]
    } else {
        names
    }
}
