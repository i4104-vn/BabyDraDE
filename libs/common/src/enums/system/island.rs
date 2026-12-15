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
