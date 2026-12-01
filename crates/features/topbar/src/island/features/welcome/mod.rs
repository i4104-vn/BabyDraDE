pub mod ui;

use std::time::Duration;

use crate::island::{IslandCtx, IslandFeature};
use ui::{build_greeting, schedule};

pub const PRIORITY: u32 = 100;
const DISPLAY_DURATION: Duration = Duration::from_secs(5);

pub struct WelcomeFeature {
    animation_started: bool,
}

impl WelcomeFeature {
    pub fn new() -> Self {
        Self {
            animation_started: false,
        }
    }
}

impl Default for WelcomeFeature {
    fn default() -> Self {
        Self::new()
    }
}

impl IslandFeature for WelcomeFeature {
    fn id(&self) -> &'static str {
        "welcome"
    }

    fn priority(&self) -> u32 {
        PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (230, crate::island::CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        ctx.override_show_for(DISPLAY_DURATION);
        build_greeting()
    }

    fn on_show(&mut self) {
        if !self.animation_started {
            self.animation_started = true;
            schedule(Duration::ZERO);
        }
    }
}
