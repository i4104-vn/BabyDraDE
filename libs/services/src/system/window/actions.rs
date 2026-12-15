use super::active::send_request;
use super::identity::{get_process_app_name, get_window_desktop_entry_id};
use crate::protocol::{Request, WindowAction, WindowTarget};
use gio::prelude::*;
use std::process::Command;

fn targeted(app_id: &str, title: &str) -> WindowTarget {
    if !title.is_empty() {
        WindowTarget::Title(title.to_string())
    } else if !app_id.is_empty() {
        WindowTarget::AppId(app_id.to_string())
    } else {
        WindowTarget::Focused
    }
}

pub fn send_window_action(action: &str) {
    let Some(action) = WindowAction::parse(action) else {
        return;
    };
    send_request(&Request::WindowAction { action });
}

pub fn close_window_by_app(app_id: &str, title: &str) {
    send_request(&Request::CloseTargeted {
        target: targeted(app_id, title),
    });
}

pub fn activate_window_by_app(app_id: &str, title: &str) {
    send_request(&Request::ActivateTargeted {
        target: targeted(app_id, title),
    });
}

pub fn close_all_windows_by_app(app_id: &str) {
    send_request(&Request::CloseAllByApp {
        app_id: app_id.to_string(),
    });
}

pub fn launch_app_window(app_id: &str, title: &str, process_id: Option<u32>) {
    let preferred = get_window_desktop_entry_id(app_id, title, process_id);
    let mut candidates: Vec<String> = Vec::new();
    for candidate in [preferred.as_deref(), Some(app_id.trim())]
        .into_iter()
        .flatten()
    {
        let cleaned = candidate
            .trim()
            .strip_suffix(".desktop")
            .unwrap_or(candidate.trim());
        if !cleaned.is_empty() && !candidates.iter().any(|candidate| candidate == cleaned) {
            candidates.push(cleaned.to_string());
        }
    }
    for info in gio::AppInfo::all() {
        let Some(id) = info.id() else {
            continue;
        };
        let cleaned = id.strip_suffix(".desktop").unwrap_or(&id);
        if candidates.iter().any(|candidate| candidate == cleaned)
            && info.launch(&[], None::<&gio::AppLaunchContext>).is_ok()
        {
            return;
        }
    }
    if let Some(executable) = process_id.and_then(get_process_app_name) {
        if !executable.trim().is_empty() {
            let _ = Command::new(executable).spawn();
        }
    }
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
