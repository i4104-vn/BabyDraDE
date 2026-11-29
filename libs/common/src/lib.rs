
#[inline]
pub fn default_true() -> bool {
    true
}

pub mod constants;
pub mod enums;
pub mod filedialog;
#[cfg(feature = "serde")]
pub mod protocol;
#[cfg(feature = "serde")]
pub mod shortcuts;

pub use constants::*;
pub use enums::*;
pub use filedialog::*;
#[cfg(feature = "serde")]
pub use shortcuts::*;
