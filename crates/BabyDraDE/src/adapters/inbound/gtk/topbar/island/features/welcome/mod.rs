mod greeting;
use crate::adapters::inbound::gtk::topbar::island::{IslandCtx, IslandFeature};
use greeting::build_greeting;
use std::time::Duration;

pub const PRIORITY: u32 = 100;
const DISPLAY_DURATION: Duration = Duration::from_secs(5);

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
        PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (
            230,
            crate::adapters::inbound::gtk::topbar::island::CAPSULE_HEIGHT,
        )
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        ctx.override_show_for(DISPLAY_DURATION);
        build_greeting()
    }
}
