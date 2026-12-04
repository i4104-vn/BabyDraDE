pub mod ui;

use std::time::Duration;

use crate::modules::shell::topbar::island::{IslandCtx, IslandFeature};
use ui::build_greeting;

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
        (230, crate::modules::shell::topbar::island::CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        ctx.override_show_for(DISPLAY_DURATION);
        build_greeting()
    }
}
