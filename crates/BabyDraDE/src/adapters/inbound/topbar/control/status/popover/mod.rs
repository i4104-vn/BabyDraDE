pub mod battery;
pub mod network;
mod popovers;
pub mod volume;

pub use popovers::{setup_status_popover, StatusPopoverContext, StatusPopovers};
