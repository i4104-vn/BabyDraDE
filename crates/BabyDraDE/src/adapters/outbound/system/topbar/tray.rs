use super::core::{send_wm_request, SystemTopbarAdapter};
use crate::adapters::outbound::tray;
use crate::application::ports::{
    AppMenuCommandPort, AppMenuReadPort, SettingsCommandPort, TrayCommandPort, TrayReadPort,
    WindowCommandPort, WindowReadPort,
};
use crate::domain::topbar::{MenuAction, MenuItem, TrayItem};
use common::protocol::{ActiveWindowInfo, Request, WindowAction};
use common::threading;
use services::system::dbus_menu::find_app_menu_service;
use services::system::{
    activate_dbus_menu_item, close_window_by_app, get_active_window, get_app_display_name_with_pid,
};
use std::process::Command;
use std::{env, path::PathBuf};

impl WindowReadPort for SystemTopbarAdapter {
    fn active_window(&self) -> Option<ActiveWindowInfo> {
        get_active_window().map(|window| ActiveWindowInfo {
            app_id: window.app_id,
            title: window.title,
            process_id: window.process_id,
        })
    }

    fn app_display_name(&self, window: &ActiveWindowInfo) -> String {
        get_app_display_name_with_pid(&window.app_id, &window.title, window.process_id)
    }
}

impl WindowCommandPort for SystemTopbarAdapter {
    fn close_window(&self, app_id: &str, title: &str) {
        close_window_by_app(app_id, title);
    }

    fn request_window_action(&self, action: WindowAction) {
        send_wm_request(&Request::WindowAction { action });
    }
}

impl TrayReadPort for SystemTopbarAdapter {
    fn tray_items(&self) -> Vec<TrayItem> {
        tray::items()
    }

    fn tray_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>> {
        tray::menu(service, path)
    }
}

impl TrayCommandPort for SystemTopbarAdapter {
    fn activate_tray_item(&self, item: &TrayItem, x: i32, y: i32, button: u32) {
        tray::activate(item, x, y, button);
    }

    fn activate_tray_menu_item(&self, service: &str, path: &str, item_id: i32) {
        activate_dbus_menu_item(service, path, item_id);
    }
}

impl AppMenuReadPort for SystemTopbarAdapter {
    fn find_app_menu_service(
        &self,
        app_id: &str,
        process_id: Option<u32>,
    ) -> Option<(String, String)> {
        find_app_menu_service(app_id, process_id)
    }

    fn app_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>> {
        tray::app_menu(service, path)
    }
}

impl AppMenuCommandPort for SystemTopbarAdapter {
    fn activate_app_menu_item(
        &self,
        service: &str,
        path: &str,
        item_id: i32,
        action: Option<&MenuAction>,
    ) {
        tray::activate_app_menu(service, path, item_id, action);
    }
}

impl SettingsCommandPort for SystemTopbarAdapter {
    fn launch_settings_app(&self) {
        let _ = threading::spawn_named("babydra-settings-launch", || {
            if Command::new("babydra-settings").spawn().is_ok() {
                return;
            }
            if let Ok(exe_path) = env::current_exe() {
                if let Some(parent) = exe_path.parent() {
                    let local_settings = parent.join("babydra-settings");
                    if local_settings.exists() && Command::new(&local_settings).spawn().is_ok() {
                        return;
                    }
                }
            }
            if let Ok(home) = env::var("HOME") {
                let user_bin = PathBuf::from(home).join(".local/bin/babydra-settings");
                let _ = Command::new(user_bin).spawn();
            }
        });
    }
}
