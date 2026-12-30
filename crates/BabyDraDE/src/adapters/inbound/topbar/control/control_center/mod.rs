pub mod modal;
pub mod modules;
mod panel;
mod sections;
pub use modal::{attach_panel_lifecycle, cancel_exiting_panels, close_all_panels, WindowSlot};
pub use panel::{create_cc_window, setup_click_outside_dismiss};
