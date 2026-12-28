use crate::enums::{ScreenshotTool, SettingsIconKind};

pub struct SettingsNavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub color: &'static str,
    pub kind: SettingsIconKind,
}

pub const CPUINFO_PATH: &str = "/proc/cpuinfo";
pub const DRM_PATH: &str = "/sys/class/drm";
pub const UNKNOWN_LABEL: &str = "Unknown";

pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp"];

pub const CLIPBOARD_SECTION_SPACING: i32 = 12;
pub const CLIPBOARD_CARD_SPACING: i32 = 22;
pub const CLIPBOARD_SWITCH_WIDTH: i32 = 140;
pub const CLIPBOARD_SWITCH_HEIGHT: i32 = 76;
pub const CLIPBOARD_ICON_SIZE: i32 = 24;
pub const CLIPBOARD_LABEL_WIDTH: i32 = 260;
pub const CLIPBOARD_SUB_HEIGHT: i32 = 20;
pub const CLIPBOARD_STRETCH_MS: u64 = 170;

pub const SOUND_ICON_SIZE: i32 = 20;
pub const SOUND_HEAD_SPACING: i32 = 14;
pub const SOUND_TEXT_SPACING: i32 = 2;
pub const TEST_SOUND_FEEDBACK_MS: u64 = 900;

pub const SETTINGS_DEFAULT_TAB: &str = "about";

pub const SETTINGS_PLACEHOLDERS: &[(&str, &str, &str, &str)] = &[(
    "keybinds",
    "settings",
    "Keybinds",
    "Keyboard shortcuts and compositor bindings will appear here.",
)];

pub const GROUP_CONNECTIVITY: [SettingsNavItem; 5] = [
    SettingsNavItem {
        id: "wifi",
        label: "Wi-Fi",
        color: "#2563EB",
        kind: SettingsIconKind::Wifi,
    },
    SettingsNavItem {
        id: "bluetooth",
        label: "Bluetooth",
        color: "#9CA3AF",
        kind: SettingsIconKind::Bluetooth,
    },
    SettingsNavItem {
        id: "vpn",
        label: "VPN & Privacy",
        color: "#9CA3AF",
        kind: SettingsIconKind::Shield,
    },
    SettingsNavItem {
        id: "certificates",
        label: "CA Certificates",
        color: "#EAB308",
        kind: SettingsIconKind::Gear,
    },
    SettingsNavItem {
        id: "hosts",
        label: "Hosts File",
        color: "#10B981",
        kind: SettingsIconKind::Document,
    },
];

pub const GROUP_DISPLAY_POWER: [SettingsNavItem; 3] = [
    SettingsNavItem {
        id: "display",
        label: "Display",
        color: "#0EA5E9",
        kind: SettingsIconKind::Monitor,
    },
    SettingsNavItem {
        id: "appearance",
        label: "Appearance",
        color: "#EC4899",
        kind: SettingsIconKind::WallpaperOrb,
    },
    SettingsNavItem {
        id: "power",
        label: "Power",
        color: "#22C55E",
        kind: SettingsIconKind::Battery,
    },
];

pub const GROUP_SYSTEM: [SettingsNavItem; 4] = [
    SettingsNavItem {
        id: "startup",
        label: "Startup Applications",
        color: "#6366F1",
        kind: SettingsIconKind::Gear,
    },
    SettingsNavItem {
        id: "apps",
        label: "Installed Apps",
        color: "#A855F7",
        kind: SettingsIconKind::Grid,
    },
    SettingsNavItem {
        id: "env",
        label: "Environment Variables",
        color: "#06B6D4",
        kind: SettingsIconKind::Gear,
    },
    SettingsNavItem {
        id: "keybinds",
        label: "Keybinds",
        color: "#F97316",
        kind: SettingsIconKind::Gear,
    },
];

pub const ABOUT_NAV_ITEM: SettingsNavItem = SettingsNavItem {
    id: "about",
    label: "About System",
    color: "#3B82F6",
    kind: SettingsIconKind::InfoCircle,
};

pub const SCREENSHOT_SHAPES: &[(ScreenshotTool, &str)] = &[
    (ScreenshotTool::Rect, "rect"),
    (ScreenshotTool::Ellipse, "ellipse"),
    (ScreenshotTool::Line, "line"),
    (ScreenshotTool::Arrow, "arrow"),
];
