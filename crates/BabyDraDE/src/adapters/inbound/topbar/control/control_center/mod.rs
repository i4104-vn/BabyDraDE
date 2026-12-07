pub mod modal;
pub mod modules;
mod panel;
mod sections;
pub use modal::{
    close_all_panels, create_cc_window, register_panel, setup_click_outside_dismiss,
    sync_cc_brightness, sync_cc_volume, unregister_panel, WindowSlot,
};
pub use modules as module;
pub use modules::{backlight, bluetooth, clean, storage, volume, vpn, wifi};
pub use sections::{header, toggle_grid};
