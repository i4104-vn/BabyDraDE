use super::{
    aliases, resolve_icon_pair, volume_icon_for, wifi_icon_for_level, wifi_icon_for_strength,
};
use common::enums::WifiSignalLevel;

const CORE_STEMS: &[&str] = &[
    "activity",
    "airplane",
    "archive",
    "arrow",
    "back",
    "battery",
    "bell",
    "bell-off",
    "bluetooth",
    "blur",
    "brightness",
    "brightness-low",
    "brightness-medium",
    "broom",
    "caffeine",
    "calendar",
    "camera",
    "check",
    "clock",
    "close",
    "command",
    "copy",
    "cut",
    "dark-mode",
    "display",
    "down",
    "download",
    "drive-harddisk",
    "edit",
    "ellipse",
    "eraser",
    "ethernet",
    "expand",
    "external-link",
    "eye",
    "eye-off",
    "folder",
    "folder-desktop",
    "folder-documents",
    "folder-download",
    "folder-music",
    "folder-new",
    "folder-pictures",
    "folder-videos",
    "forward",
    "gsconnect",
    "heart",
    "info",
    "keyboard",
    "line",
    "link",
    "location",
    "lock",
    "logout",
    "mail",
    "microphone",
    "minus",
    "music",
    "next",
    "night-light",
    "paste",
    "pause",
    "performance",
    "play",
    "plus",
    "power",
    "previous",
    "privacy",
    "rect",
    "refresh",
    "rename",
    "restart",
    "search",
    "server",
    "settings",
    "shield",
    "sidebar",
    "sleep",
    "star",
    "stop",
    "terminal",
    "text",
    "trash",
    "unlock",
    "up",
    "user",
    "user-home",
    "user-trash",
    "view-grid",
    "view-list",
    "volume",
    "volume-low",
    "volume-medium",
    "volume-mute",
    "webcam",
    "wifi",
    "wifi-1",
    "wifi-2",
    "wifi-3",
    "wifi-off",
    "zoom-fit",
    "zoom-in",
    "zoom-out",
];

#[test]
fn core_stems_resolve_to_svg_pairs() {
    for stem in CORE_STEMS {
        let (dark, light) = resolve_icon_pair(stem)
            .unwrap_or_else(|| panic!("built-in icon stem must resolve: {stem}"));
        assert!(dark.contains("<svg"), "dark svg missing <svg: {stem}");
        assert!(light.contains("<svg"), "light svg missing <svg: {stem}");
        assert!(
            dark.contains("#ffffff"),
            "dark svg must use #ffffff so get_icon_colored can recolor: {stem}"
        );
        assert!(
            light.contains("#1c1c1e"),
            "light svg must use #1c1c1e so get_icon_colored can recolor: {stem}"
        );
    }
}

#[test]
fn every_alias_target_resolves() {
    for (alias, target) in aliases().iter() {
        assert!(
            resolve_icon_pair(alias).is_some(),
            "alias {alias} -> {target} must resolve"
        );
    }
}

#[test]
fn volume_icon_for_maps_levels() {
    assert_eq!(volume_icon_for(50.0, true), "volume-mute");
    assert_eq!(volume_icon_for(0.0, false), "volume-mute");
    assert_eq!(volume_icon_for(20.0, false), "volume-low");
    assert_eq!(volume_icon_for(33.0, false), "volume-low");
    assert_eq!(volume_icon_for(34.0, false), "volume-medium");
    assert_eq!(volume_icon_for(66.0, false), "volume-medium");
    assert_eq!(volume_icon_for(67.0, false), "volume");
    assert_eq!(volume_icon_for(100.0, false), "volume");
}

#[test]
fn wifi_icon_for_strength_maps_levels() {
    assert_eq!(wifi_icon_for_strength(0), "wifi-1");
    assert_eq!(wifi_icon_for_strength(33), "wifi-1");
    assert_eq!(wifi_icon_for_strength(34), "wifi-2");
    assert_eq!(wifi_icon_for_strength(66), "wifi-2");
    assert_eq!(wifi_icon_for_strength(67), "wifi-3");
    assert_eq!(wifi_icon_for_strength(100), "wifi-3");
}

#[test]
fn wifi_icon_for_level_maps_tiers() {
    assert_eq!(wifi_icon_for_level(WifiSignalLevel::Low), "wifi-1");
    assert_eq!(wifi_icon_for_level(WifiSignalLevel::Normal), "wifi-2");
    assert_eq!(wifi_icon_for_level(WifiSignalLevel::High), "wifi-3");
}

#[test]
fn user_desktop_alias_resolves_to_folder_desktop() {
    assert_eq!(
        resolve_icon_pair("user-desktop"),
        resolve_icon_pair("folder-desktop")
    );
}
