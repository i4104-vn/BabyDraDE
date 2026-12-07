pub mod capture;
pub mod desktop;
#[cfg(test)]
pub mod in_memory;
pub mod island;
pub mod pam;
pub mod protocol;
pub mod system;
pub mod tray;

pub use capture::SystemCaptureAdapter;
pub use desktop::SystemDesktopAdapter;
pub use island::{clipboard, media, recording};
pub use pam::PamPasswordVerifier;
