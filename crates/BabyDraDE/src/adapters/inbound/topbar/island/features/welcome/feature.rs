use super::greeting;
use crate::adapters::inbound::topbar::island::{IslandCtx, IslandFeature};
use common::constants::island::{CAPSULE_HEIGHT, WELCOME_CAPSULE_WIDTH};

use common::constants::island::{WELCOME_DISPLAY_DURATION, WELCOME_PRIORITY};

#[derive(Default)]
pub struct WelcomeFeature;

impl WelcomeFeature {
    pub fn new() -> Self {
        Self
    }
}

impl IslandFeature for WelcomeFeature {
    fn id(&self) -> &'static str {
        "welcome"
    }

    fn priority(&self) -> u32 {
        WELCOME_PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (WELCOME_CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        ctx.override_show_for(WELCOME_DISPLAY_DURATION);
        greeting::build_greeting()
    }
}
