use crate::domain::topbar::{MenuItem, ProcessUsage, TrayItem};
use common::protocol::{ActiveWindowInfo, WindowAction};

pub trait WindowReadPort: Send + Sync {
    fn active_window(&self) -> Option<ActiveWindowInfo>;
    fn windows(&self) -> Vec<ActiveWindowInfo>;
    fn app_display_name(&self, window: &ActiveWindowInfo) -> String;
    fn process_usage(&self, pid: u32) -> Option<ProcessUsage>;
}

pub trait WindowCommandPort: Send + Sync {
    fn close_window(&self, app_id: &str, title: &str);
    fn activate_window(&self, app_id: &str, title: &str);
    fn close_all_windows(&self, app_id: &str);
    fn new_window(&self, app_id: &str, title: &str, process_id: Option<u32>);
    fn request_window_action(&self, action: WindowAction);
    fn cycle_windows(&self, backwards: bool);
    fn commit_window_cycle(&self);
}

pub trait TrayReadPort: Send + Sync {
    fn tray_items(&self) -> Vec<TrayItem>;
    fn tray_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>>;
}

pub trait TrayCommandPort: Send + Sync {
    fn activate_tray_item(&self, item: &TrayItem, x: i32, y: i32, button: u32);
    fn activate_tray_menu_item(&self, service: &str, path: &str, item_id: i32);
}

pub trait SettingsCommandPort: Send + Sync {
    fn launch_settings_app(&self);
}
