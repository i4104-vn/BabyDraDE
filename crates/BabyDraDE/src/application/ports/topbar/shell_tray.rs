use crate::domain::topbar::{MenuAction, MenuItem, TrayItem};
use common::protocol::{ActiveWindowInfo as ActiveWindow, WindowAction};

pub trait WindowReadPort: Send + Sync {
    fn active_window(&self) -> Option<ActiveWindow>;
    fn app_display_name(&self, window: &ActiveWindow) -> String;
}

pub trait WindowCommandPort: Send + Sync {
    fn close_window(&self, app_id: &str, title: &str);
    fn request_window_action(&self, action: WindowAction);
}

pub trait TrayReadPort: Send + Sync {
    fn tray_items(&self) -> Vec<TrayItem>;
    fn tray_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>>;
}

pub trait TrayCommandPort: Send + Sync {
    fn activate_tray_item(&self, item: &TrayItem, x: i32, y: i32, button: u32);
    fn activate_tray_menu_item(&self, service: &str, path: &str, item_id: i32);
}

pub trait AppMenuReadPort: Send + Sync {
    fn find_app_menu_service(
        &self,
        app_id: &str,
        process_id: Option<u32>,
    ) -> Option<(String, String)>;
    fn app_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>>;
}

pub trait AppMenuCommandPort: Send + Sync {
    fn activate_app_menu_item(
        &self,
        service: &str,
        path: &str,
        item_id: i32,
        action: Option<&MenuAction>,
    );
}

pub trait SettingsCommandPort: Send + Sync {
    fn launch_settings_app(&self);
}
