use crate::application::ports::WindowReadPort;
use std::cell::RefCell;

pub mod clock;
pub mod control_center;
mod layout;
pub mod panel;
pub mod status;
pub mod system_monitor;
pub mod tray;

pub(crate) use panel::{
    attach_tray, build_panel_window, create_status_section, PanelWindowContext,
};

pub(super) fn active_window_changed(
    last: &RefCell<Option<(String, String)>>,
    reader: &dyn WindowReadPort,
) -> bool {
    let current = reader
        .active_window()
        .map(|window| (window.app_id, window.title));
    let mut last = last.borrow_mut();
    let changed = last.as_ref() != current.as_ref();
    *last = current;
    changed
}
