use std::time::Duration;

pub const LOCK_NAMESPACE: &str = "babydra-lock";
pub const LOCK_CLOCK_INTERVAL_SECONDS: u32 = 1;
pub const LOCK_AVATAR_SIZE: i32 = 110;
pub const LOCK_STATUS_RESET: Duration = Duration::from_millis(1600);
pub const LOCK_FOCUS_DELAY: Duration = Duration::from_millis(100);
pub const LOCK_STACK_TRANSITION: Duration = Duration::from_millis(60);
pub const LOCK_BLUR_DIVISORS: [i32; 3] = [8, 16, 28];
pub const LOCK_BLUR_FIRST_DELAY: Duration = Duration::from_millis(10);
pub const LOCK_BLUR_STEP_DELAY: Duration = Duration::from_millis(70);
pub const LOCK_BLUR_REVERSE_DELAY: Duration = Duration::from_millis(35);
pub const LOCK_BLUR_FADE_DURATION: Duration = Duration::from_millis(240);
pub const LOCK_REVERSE_FADE_DURATION: Duration = Duration::from_millis(200);
pub const LOCK_FADE_IN_DURATION: Duration = Duration::from_millis(420);
pub const LOCK_FADE_OUT_DURATION: Duration = Duration::from_millis(360);
