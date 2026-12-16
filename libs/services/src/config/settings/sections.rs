use super::paths::{
    get_blur_config_path, get_clipboard_config_path, get_conf_path, get_cursor_config_path,
    get_desktop_config_path, get_display_config_path, get_input_config_path,
};
use super::setup::{save_root, save_root_or_log, save_section_or_log};
use crate::config::store;
use crate::models::{
    AutostartConfig, BabyDraConfig, BlurConfig, ClipboardConfig, CursorConfig, DesktopConfig,
    DisplayConfig, GestureConfig, LockscreenConfig, MouseConfig, NotificationConfig, PowerConfig,
    TouchpadConfig, WallpaperConfig,
};
use std::path::Path;

pub fn load_babydra_config() -> BabyDraConfig {
    load_babydra_config_from(&get_conf_path())
}

pub fn load_babydra_config_from(path: &Path) -> BabyDraConfig {
    store::load_root(path)
}

pub fn save_babydra_config(config: &BabyDraConfig) {
    save_root_or_log(&get_conf_path(), config, "main");
}

pub fn load_display_config() -> DisplayConfig {
    load_display_config_from(&get_display_config_path())
}

pub fn load_display_config_from(path: &Path) -> DisplayConfig {
    store::load_section(path, "display")
}

pub fn save_display_config(display: &DisplayConfig) {
    save_section_or_log(&get_display_config_path(), "display", display);
}

pub fn load_desktop_config() -> DesktopConfig {
    store::load_section(&get_desktop_config_path(), "desktop")
}

pub fn save_desktop_config(desktop: &DesktopConfig) {
    save_section_or_log(&get_desktop_config_path(), "desktop", desktop);
}

pub fn load_lockscreen_config() -> LockscreenConfig {
    load_babydra_config().lockscreen
}

pub fn load_lockscreen_config_from(path: &Path) -> LockscreenConfig {
    load_babydra_config_from(path).lockscreen
}

pub fn save_lockscreen_config(lockscreen: &LockscreenConfig) {
    let mut config = load_babydra_config();
    config.lockscreen = lockscreen.clone();
    save_babydra_config(&config);
}

pub fn load_clipboard_config() -> ClipboardConfig {
    store::load_section(&get_clipboard_config_path(), "clipboard")
}

pub fn save_clipboard_config(clipboard: &ClipboardConfig) {
    save_section_or_log(&get_clipboard_config_path(), "clipboard", clipboard);
}

pub fn load_blur_config() -> BlurConfig {
    store::load_section(&get_blur_config_path(), "blur")
}

pub fn save_blur_config(blur: &BlurConfig) {
    save_section_or_log(&get_blur_config_path(), "blur", blur);
}

pub fn load_cursor_config() -> CursorConfig {
    store::load_section(&get_cursor_config_path(), "cursor")
}

pub fn save_cursor_config(cursor: &CursorConfig) {
    save_section_or_log(&get_cursor_config_path(), "cursor", cursor);
}

pub fn load_mouse_config() -> MouseConfig {
    store::load_section(&get_input_config_path(), "mouse")
}

pub fn save_mouse_config(mouse: &MouseConfig) {
    save_section_or_log(&get_input_config_path(), "mouse", mouse);
}

pub fn load_touchpad_config() -> TouchpadConfig {
    store::load_section(&get_input_config_path(), "touchpad")
}

pub fn save_touchpad_config(touchpad: &TouchpadConfig) {
    save_section_or_log(&get_input_config_path(), "touchpad", touchpad);
}

pub fn load_gesture_config() -> GestureConfig {
    store::load_section(&get_input_config_path(), "gestures")
}

pub fn save_gesture_config(gestures: &GestureConfig) {
    save_section_or_log(&get_input_config_path(), "gestures", gestures);
}

pub fn load_autostart_config() -> AutostartConfig {
    load_autostart_config_from(&get_conf_path())
}

fn load_autostart_config_from(path: &Path) -> AutostartConfig {
    let mut config = load_babydra_config_from(path);
    if config.autostart.migrate_legacy_commands() {
        save_root_or_log(path, &config, "main");
    }
    config.autostart
}

pub fn save_autostart_config(autostart: &AutostartConfig) {
    let mut config = load_babydra_config();
    config.autostart = autostart.clone();
    save_babydra_config(&config);
}

pub fn load_power_config() -> PowerConfig {
    load_babydra_config().power
}

pub fn save_power_config(power: &PowerConfig) {
    let mut config = load_babydra_config();
    config.power = power.clone();
    save_babydra_config(&config);
}

pub fn load_wallpaper_config() -> WallpaperConfig {
    load_babydra_config().wallpaper
}

pub fn save_wallpaper_config(wallpaper: &WallpaperConfig) -> std::io::Result<()> {
    let mut config = load_babydra_config();
    config.wallpaper = wallpaper.clone();
    save_root(&get_conf_path(), &config)
}

pub fn load_notification_config() -> NotificationConfig {
    load_babydra_config().notification
}

pub fn save_notification_config(notification: &NotificationConfig) {
    let mut config = load_babydra_config();
    config.notification = notification.clone();
    save_babydra_config(&config);
}

pub fn invalidate_cache() {
    store::invalidate_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_autostart_config_migrates_legacy_commands_and_persists() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("babydra.toml");
        std::fs::write(
            &path,
            r#"
custom = "kept"

[autostart]
commands = ["babydra-desktop &", "my-app --daemon", "babydra-topbar"]
"#,
        )
        .expect("write config");

        let config = load_autostart_config_from(&path);
        assert_eq!(
            config.commands,
            vec!["BabyDraDE".to_string(), "my-app --daemon".to_string(),]
        );

        let doc = store::read_doc(&path);
        assert_eq!(
            doc.get("custom").and_then(|value| value.as_str()),
            Some("kept")
        );

        let reloaded = load_autostart_config_from(&path);
        assert_eq!(reloaded, config);
    }

    #[test]
    fn lockscreen_config_lives_in_root_config() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("babydra.toml");
        std::fs::write(
            &path,
            "[lockscreen]\nbackground = \"/bg.jpg\"\navatar = \"/av.png\"\n[autostart]\ncommands = [\"a\"]\n",
        )
        .expect("write config");

        let lockscreen = load_lockscreen_config_from(&path);
        assert_eq!(lockscreen.background, "/bg.jpg");
        assert_eq!(lockscreen.avatar, "/av.png");
        assert!(lockscreen.cava_enabled);

        let mut config = load_babydra_config_from(&path);
        config.lockscreen.background = "/new-bg.jpg".to_string();
        config.lockscreen.cava_enabled = false;
        save_root_or_log(&path, &config, "main");

        let reloaded = load_lockscreen_config_from(&path);
        assert_eq!(reloaded.background, "/new-bg.jpg");
        assert_eq!(reloaded.avatar, "/av.png");
        assert!(!reloaded.cava_enabled);
        assert_eq!(
            load_babydra_config_from(&path).autostart.commands,
            vec!["a"]
        );
    }
}
