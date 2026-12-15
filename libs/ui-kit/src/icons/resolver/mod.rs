use common::enums::WifiSignalLevel;
use std::collections::HashMap;
use std::sync::OnceLock;
mod pairs;
#[cfg(test)]
mod tests;

fn aliases() -> &'static HashMap<String, String> {
    static ALIASES: OnceLock<HashMap<String, String>> = OnceLock::new();
    ALIASES.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icon_aliases.json"
        )))
        .unwrap_or_default()
    })
}

pub fn resolve_icon_pair(name: &str) -> Option<(&'static str, &'static str)> {
    let canonical = aliases().get(name).map(String::as_str).unwrap_or(name);
    pairs::resolve(canonical)
}

pub fn resolve_icon(name: &str, dark_mode: bool) -> Option<&'static str> {
    let (dark, light) = resolve_icon_pair(name)?;
    Some(if dark_mode { dark } else { light })
}

/// Built-in icon stem for a volume level (0-100): mute / low / medium / high.
pub fn volume_icon_for(volume: f64, muted: bool) -> &'static str {
    match () {
        _ if muted || volume == 0.0 => "volume-mute",
        _ if volume <= 33.0 => "volume-low",
        _ if volume <= 66.0 => "volume-medium",
        _ => "volume",
    }
}

/// Built-in icon stem for a Wi-Fi signal tier: 1 arc (`wifi-1`) for
/// [`WifiSignalLevel::Low`] up to 3 arcs (`wifi-3`) for
/// [`WifiSignalLevel::High`]; disconnected uses `wifi-off`.
#[must_use]
pub fn wifi_icon_for_level(level: WifiSignalLevel) -> &'static str {
    match level {
        WifiSignalLevel::Low => "wifi-1",
        WifiSignalLevel::Normal => "wifi-2",
        WifiSignalLevel::High => "wifi-3",
    }
}

/// Built-in icon stem for a Wi-Fi signal strength percent (0-100), quantized
/// to a [`WifiSignalLevel`] first so percent jitter inside a tier keeps the
/// same icon.
#[must_use]
pub fn wifi_icon_for_strength(strength: u8) -> &'static str {
    wifi_icon_for_level(WifiSignalLevel::from_percent(strength))
}
