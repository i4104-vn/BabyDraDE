
use crate::protocol::{Request, WindowAction, WindowTarget};

use super::active::send_request;

pub fn send_window_action(action: &str) {
    let Some(action) = WindowAction::parse(action) else {
        return;
    };
    send_request(&Request::WindowAction { action });
}

pub fn close_window_by_app(app_id: &str, title: &str) {
    let target = if !app_id.is_empty() {
        WindowTarget::AppId(app_id.to_string())
    } else if !title.is_empty() {
        WindowTarget::Title(title.to_string())
    } else {
        WindowTarget::Focused
    };
    send_request(&Request::CloseTargeted { target });
}

pub fn minimize_active_window() {
    send_request(&Request::WindowAction {
        action: WindowAction::Minimize,
    });
}

pub fn maximize_active_window() {
    send_request(&Request::WindowAction {
        action: WindowAction::Maximize,
    });
}

pub fn toggle_fullscreen_active_window() {
    send_request(&Request::WindowAction {
        action: WindowAction::Fullscreen,
    });
}
