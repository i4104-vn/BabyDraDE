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
