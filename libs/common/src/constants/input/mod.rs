pub mod clipboard;
#[expect(
    clippy::module_inception,
    reason = "the input constants topic keeps its historical module name"
)]
pub mod input;
pub mod launcher;
pub mod switcher;

pub use clipboard::*;
pub use input::*;
pub use launcher::*;
pub use switcher::*;
