
use super::RotationDriver;

#[derive(Clone, Copy, Debug)]
pub(super) struct DriverEntry {
    pub(super) name: &'static str,
    pub(super) aliases: &'static [&'static str],
    pub(super) probe: fn() -> Option<Box<dyn RotationDriver>>,
}

impl DriverEntry {
    pub(super) fn matches(&self, selection: &str) -> bool {
        let value = selection.trim().to_ascii_lowercase();
        self.name == value || self.aliases.iter().any(|alias| *alias == value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriverSelection {
    Auto,
    Named(String),
}

impl DriverSelection {
    pub fn from_config(value: Option<&str>) -> Self {
        match value.map(str::trim).filter(|value| !value.is_empty()) {
            None => Self::Auto,
            Some("auto") => Self::Auto,
            Some(name) => Self::Named(name.to_ascii_lowercase()),
        }
    }
}
