use crate::config::store;
use crate::models::{
    AutostartConfig, BabyDraConfig, BlurConfig, ClipboardConfig, CursorConfig, DesktopConfig,
    DisplayConfig, GestureConfig, LockscreenConfig, MouseConfig, NotificationConfig, PowerConfig,
    TouchpadConfig, WallpaperConfig,
};

use std::path::Path;

use super::paths::{
    get_blur_config_path, get_clipboard_config_path, get_conf_path, get_cursor_config_path,
    get_desktop_config_path, get_display_config_path, get_input_config_path,
    get_lockscreen_config_path,
};
use super::setup::{save_root, save_root_or_log, save_section_or_log};

/// Loads the root configuration, falling back to defaults.
pub fn load_babydra_config() -> BabyDraConfig {
    store::load_root(&get_conf_path())
}

/// Saves the root configuration, preserving unknown keys.
pub fn save_babydra_config(config: &BabyDraConfig) {
    save_root_or_log(&get_conf_path(), config, "main");
}

/// Loads the display section from its dedicated file.
pub fn load_display_config() -> DisplayConfig {
    load_display_config_from(&get_display_config_path())
}

/// Loads the display section from a caller-supplied file.
pub fn load_display_config_from(path: &Path) -> DisplayConfig {
    store::load_section(path, "display")
}

/// Saves the display section to its dedicated file.
pub fn save_display_config(display: &DisplayConfig) {
    save_section_or_log(&get_display_config_path(), "display", display);
}

/// Loads the desktop section from its dedicated file.
pub fn load_desktop_config() -> DesktopConfig {
    store::load_section(&get_desktop_config_path(), "desktop")
}

/// Saves the desktop section to its dedicated file.
pub fn save_desktop_config(desktop: &DesktopConfig) {
    save_section_or_log(&get_desktop_config_path(), "desktop", desktop);
}

/// Loads the lockscreen section from its dedicated file.
pub fn load_lockscreen_config() -> LockscreenConfig {
    store::load_section(&get_lockscreen_config_path(), "lockscreen")
}

/// Saves the lockscreen section to its dedicated file.
pub fn save_lockscreen_config(lockscreen: &LockscreenConfig) {
    save_section_or_log(&get_lockscreen_config_path(), "lockscreen", lockscreen);
}

/// Loads the clipboard section from its dedicated file.
pub fn load_clipboard_config() -> ClipboardConfig {
    store::load_section(&get_clipboard_config_path(), "clipboard")
}

/// Saves the clipboard section to its dedicated file.
pub fn save_clipboard_config(clipboard: &ClipboardConfig) {
    save_section_or_log(&get_clipboard_config_path(), "clipboard", clipboard);
}

/// Loads the blur section from its dedicated file.
pub fn load_blur_config() -> BlurConfig {
    store::load_section(&get_blur_config_path(), "blur")
}

/// Saves the blur section to its dedicated file.
pub fn save_blur_config(blur: &BlurConfig) {
    save_section_or_log(&get_blur_config_path(), "blur", blur);
}

/// Loads the cursor section from its dedicated file.
pub fn load_cursor_config() -> CursorConfig {
    store::load_section(&get_cursor_config_path(), "cursor")
}

/// Saves the cursor section to its dedicated file.
pub fn save_cursor_config(cursor: &CursorConfig) {
    save_section_or_log(&get_cursor_config_path(), "cursor", cursor);
}

/// Loads the mouse section from the input file.
pub fn load_mouse_config() -> MouseConfig {
    store::load_section(&get_input_config_path(), "mouse")
}

/// Saves the mouse section to the input file.
pub fn save_mouse_config(mouse: &MouseConfig) {
    save_section_or_log(&get_input_config_path(), "mouse", mouse);
}

/// Loads the touchpad section from the input file.
pub fn load_touchpad_config() -> TouchpadConfig {
    store::load_section(&get_input_config_path(), "touchpad")
}

/// Saves the touchpad section to the input file.
pub fn save_touchpad_config(touchpad: &TouchpadConfig) {
    save_section_or_log(&get_input_config_path(), "touchpad", touchpad);
}

/// Loads the gesture section from the input file.
pub fn load_gesture_config() -> GestureConfig {
    store::load_section(&get_input_config_path(), "gestures")
}

/// Saves the gesture section to the input file.
pub fn save_gesture_config(gestures: &GestureConfig) {
    save_section_or_log(&get_input_config_path(), "gestures", gestures);
}

/// Reads the autostart section from the root configuration.
pub fn load_autostart_config() -> AutostartConfig {
    load_babydra_config().autostart
}

/// Writes the autostart section into the root configuration.
pub fn save_autostart_config(autostart: &AutostartConfig) {
    let mut config = load_babydra_config();
    config.autostart = autostart.clone();
    save_babydra_config(&config);
}

/// Reads the power section from the root configuration.
pub fn load_power_config() -> PowerConfig {
    load_babydra_config().power
}

/// Writes the power section into the root configuration.
pub fn save_power_config(power: &PowerConfig) {
    let mut config = load_babydra_config();
    config.power = power.clone();
    save_babydra_config(&config);
}

/// Reads the wallpaper section from the root configuration.
pub fn load_wallpaper_config() -> WallpaperConfig {
    load_babydra_config().wallpaper
}

/// Writes the wallpaper section and returns any I/O error.
pub fn save_wallpaper_config(wallpaper: &WallpaperConfig) -> std::io::Result<()> {
    let mut config = load_babydra_config();
    config.wallpaper = wallpaper.clone();
    save_root(&get_conf_path(), &config)
}

/// Reads the notification section from the root configuration.
pub fn load_notification_config() -> NotificationConfig {
    load_babydra_config().notification
}

/// Writes the notification section into the root configuration.
pub fn save_notification_config(notification: &NotificationConfig) {
    let mut config = load_babydra_config();
    config.notification = notification.clone();
    save_babydra_config(&config);
}

/// Clears the cached configuration documents.
pub fn invalidate_cache() {
    store::invalidate_all();
}
