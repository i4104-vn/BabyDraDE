pub mod capture;
pub mod desktop;
pub mod island;
pub mod pam;
pub mod protocol;
pub mod system;
pub mod tray;

pub use capture::screenshot;
pub use island::{clipboard, media, recording};
