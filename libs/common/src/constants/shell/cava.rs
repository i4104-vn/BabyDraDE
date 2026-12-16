use std::time::Duration;

pub const CAVA_PROGRAM: &str = "cava";
pub const CAVA_SPAWN_RETRY_DELAY: Duration = Duration::from_secs(1);
pub const CAVA_DEFAULT_BARS: usize = 32;
pub const CAVA_MAX_BARS: usize = 512;
pub const CAVA_DEFAULT_FRAMERATE: u32 = 60;
pub const CAVA_DEFAULT_ASCII_MAX_RANGE: u32 = 1000;
pub const CAVA_DEFAULT_BAR_DELIMITER: u8 = b';';
pub const CAVA_DEFAULT_FRAME_DELIMITER: u8 = b'\n';
