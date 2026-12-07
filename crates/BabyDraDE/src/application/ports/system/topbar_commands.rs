use crate::domain::island::ClipboardEntry;
use crate::domain::topbar::{MenuAction, TrayItem};
use common::protocol::WindowAction;

pub trait TopbarCommandPort: Send + Sync {
    fn activate_app_menu_item(
        &self,
        service: &str,
        path: &str,
        item_id: i32,
        action: Option<&MenuAction>,
    );
    fn activate_tray_item(&self, item: &TrayItem, x: i32, y: i32, button: u32);
    fn activate_tray_menu_item(&self, service: &str, path: &str, item_id: i32);
    fn set_ime_language(&self, language: &str);
    fn set_ime_method(&self, method: &str);
    fn set_ime_charset(&self, charset: &str);
    fn set_bluetooth_enabled(&self, enabled: bool);
    fn set_night_light_active(&self, enabled: bool);
    fn set_volume(&self, volume: f64);
    fn set_muted(&self, muted: bool);
    fn set_brightness(&self, brightness: f64);
    fn launch_settings_app(&self);
    fn copy_clipboard(&self, entry: &ClipboardEntry);
    fn control_media(&self, command: &str);
    fn close_window(&self, app_id: &str, title: &str);
    fn request_window_action(&self, action: WindowAction);
}
