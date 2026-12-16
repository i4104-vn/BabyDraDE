mod config;
mod error;
mod frame;
mod service;

#[cfg(test)]
mod tests;

pub use common::constants::shell::cava::CAVA_SPAWN_RETRY_DELAY;
pub use common::constants::shell::cava::{
    CAVA_DEFAULT_ASCII_MAX_RANGE, CAVA_DEFAULT_BARS, CAVA_DEFAULT_BAR_DELIMITER,
    CAVA_DEFAULT_FRAMERATE, CAVA_DEFAULT_FRAME_DELIMITER, CAVA_MAX_BARS, CAVA_PROGRAM,
};
pub use common::enums::CavaInputMethod;
pub use common::enums::PlaybackState;
pub use config::{CavaConfig, CavaConfigBuilder};
pub use error::CavaError;
pub use frame::SpectrumFrame;
pub use service::{is_available, is_program_available, CavaService};
