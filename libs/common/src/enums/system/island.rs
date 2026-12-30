#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryNotice {
    ChargingStarted,
    LowBattery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkKind {
    Disconnected,
    Wifi,
    Ethernet,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WifiSignalLevel {
    #[default]
    Low,
    Normal,
    High,
}

impl WifiSignalLevel {
    #[must_use]
    pub fn from_percent(percent: u8) -> Self {
        match percent {
            0..=33 => Self::Low,
            34..=66 => Self::Normal,
            _ => Self::High,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RecordingMode {
    #[default]
    Fullscreen,
    SingleOutput(String),
    Area(RecordingArea),
    Window(String),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecordingArea {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingError {
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraySyncMode {
    Initial,
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandIpcCommand {
    Trigger(&'static str),
    Retry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkConnectionState {
    Connected,
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuteState {
    Muted,
    Unmuted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSource {
    Ac,
    Battery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightLightState {
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerLockState {
    Locked,
    Unlocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperReadiness {
    Ready,
    Pending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperFreeze {
    Frozen,
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayIconSync {
    Changed,
    Unchanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingAlertState {
    Alert,
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverState {
    Hovered,
    Idle,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RecordingStatus {
    #[default]
    Idle,
    Recording,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayExpansionState {
    Expanded,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandBracketVisibility {
    Stacked,
    Single,
}
