pub mod modal;
pub mod modules;
mod panel;
mod sections;
pub use modal::{
    close_all_panels, create_cc_window, register_panel, setup_click_outside_dismiss,
    unregister_panel, WindowSlot,
};
