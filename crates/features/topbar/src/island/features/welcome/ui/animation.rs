use std::time::Duration;

/// Welcome feature animation constants — reduced from ~1.8s to ~1.0s total.
pub mod constants {
    /// Fall phase duration (ms)
    pub const FALL_DURATION: u64 = 400;
    /// Settle phase duration (ms)
    pub const SETTLE_DURATION: u64 = 400;
    /// Morph phase duration (ms)
    pub const MORPH_DURATION: u64 = 200;
    /// Total animation duration (ms) = FALL + SETTLE + MORPH
    pub const TOTAL_DURATION: u64 = FALL_DURATION + SETTLE_DURATION + MORPH_DURATION;
}

/// Welcome animation tick timing
pub mod tick {
    use super::constants;

    /// Delay before welcome starts (ms)
    pub const START_DELAY: u64 = 200;
    /// How long to show the welcome before island takes over (ms)
    pub const SHOW_DURATION: u64 = constants::TOTAL_DURATION;
    /// Grace period after welcome before auto-collapse (ms)
    pub const COLLAPSE_GRACE: u64 = 300;
}

/// Animation phase boundaries (ms from start)
pub mod phase {
    use super::constants;

    /// Falls ends at this time (ms)
    pub const FALL_END: u64 = constants::FALL_DURATION;
    /// Settle ends at this time (ms)
    pub const SETTLE_END: u64 = constants::FALL_DURATION + constants::SETTLE_DURATION;
    /// Morph ends at this time (ms) = TOTAL_DURATION
    pub const MORPH_END: u64 = constants::TOTAL_DURATION;
}

/// Schedule the welcome animation to start after the delay.
pub fn schedule(_duration: Duration) {
    // Schedule the welcome animation to start after the delay
    // (Implementation deferred to mod.rs on_show)
}
