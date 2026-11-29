
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonitorOrientation {
    Normal,
    Rotate90,
    Rotate180,
    Rotate270,
    Flipped,
    Flipped90,
    Flipped180,
    Flipped270,
}

impl MonitorOrientation {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "normal" | "0" => Some(Self::Normal),
            "90" | "left" => Some(Self::Rotate90),
            "180" | "inverted" => Some(Self::Rotate180),
            "270" | "right" => Some(Self::Rotate270),
            "flipped" => Some(Self::Flipped),
            "flipped-90" => Some(Self::Flipped90),
            "flipped-180" => Some(Self::Flipped180),
            "flipped-270" => Some(Self::Flipped270),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Rotate90 => "90",
            Self::Rotate180 => "180",
            Self::Rotate270 => "270",
            Self::Flipped => "flipped",
            Self::Flipped90 => "flipped-90",
            Self::Flipped180 => "flipped-180",
            Self::Flipped270 => "flipped-270",
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_monitor_width() -> u32 {
    1920
}

fn default_monitor_height() -> u32 {
    1080
}

fn default_refresh_rate() -> f64 {
    60.0
}

fn default_orientation() -> String {
    "normal".to_string()
}

fn default_scale() -> f64 {
    1.0
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DisplayMonitorSetting {
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_monitor_width")]
    pub resolution_width: u32,
    #[serde(default = "default_monitor_height")]
    pub resolution_height: u32,
    #[serde(default = "default_refresh_rate")]
    pub refresh_rate: f64,
    #[serde(default)]
    pub position_x: i32,
    #[serde(default)]
    pub position_y: i32,
    #[serde(default = "default_orientation")]
    pub orientation: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_scale")]
    pub scale: f64,
}

impl Default for DisplayMonitorSetting {
    fn default() -> Self {
        Self {
            name: String::new(),
            resolution_width: default_monitor_width(),
            resolution_height: default_monitor_height(),
            refresh_rate: default_refresh_rate(),
            position_x: 0,
            position_y: 0,
            orientation: default_orientation(),
            enabled: default_true(),
            scale: default_scale(),
        }
    }
}

impl DisplayMonitorSetting {
    pub fn parsed_orientation(&self) -> Option<MonitorOrientation> {
        MonitorOrientation::parse(&self.orientation)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct DisplayConfig {
    #[serde(default)]
    pub monitors: Vec<DisplayMonitorSetting>,
    #[serde(default)]
    pub auto_rotate: Option<bool>,
    #[serde(default)]
    pub auto_rotate_driver: Option<String>,
}

impl DisplayConfig {
    pub fn orientation_for(&self, connector: &str) -> Option<MonitorOrientation> {
        self.monitors
            .iter()
            .find(|monitor| monitor.enabled && monitor.name.eq_ignore_ascii_case(connector))
            .and_then(DisplayMonitorSetting::parsed_orientation)
    }

    pub fn primary_orientation(&self) -> Option<MonitorOrientation> {
        self.monitors
            .iter()
            .find(|monitor| monitor.enabled)
            .and_then(DisplayMonitorSetting::parsed_orientation)
    }
}

#[cfg(test)]
mod tests {
    use super::{DisplayConfig, DisplayMonitorSetting, MonitorOrientation};

    #[test]
    fn parsed_orientation_accepts_config_and_wlr_randr_values() {
        assert_eq!(
            MonitorOrientation::parse("  FLIPPED-90 "),
            Some(MonitorOrientation::Flipped90)
        );
        assert_eq!(
            MonitorOrientation::parse("0"),
            Some(MonitorOrientation::Normal)
        );
        assert_eq!(
            MonitorOrientation::parse("270"),
            Some(MonitorOrientation::Rotate270)
        );
        assert_eq!(MonitorOrientation::parse("sideways"), None);
    }

    #[test]
    fn orientation_for_ignores_disabled_and_unknown_monitors() {
        let matching = DisplayMonitorSetting {
            name: "edp-1".to_string(),
            orientation: "90".to_string(),
            ..DisplayMonitorSetting::default()
        };
        let disabled = DisplayMonitorSetting {
            name: "HDMI-A-1".to_string(),
            orientation: "270".to_string(),
            enabled: false,
            ..DisplayMonitorSetting::default()
        };

        let config = DisplayConfig {
            monitors: vec![matching, disabled],
            ..DisplayConfig::default()
        };

        assert_eq!(
            config.orientation_for("eDP-1"),
            Some(MonitorOrientation::Rotate90)
        );
        assert_eq!(config.orientation_for("HDMI-A-1"), None);
        assert_eq!(config.orientation_for("DP-1"), None);
    }
}
