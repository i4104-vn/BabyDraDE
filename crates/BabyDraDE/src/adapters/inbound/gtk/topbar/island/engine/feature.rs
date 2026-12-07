pub const CAPSULE_WIDTH: i32 = 180;
pub const PLAYER_CAPSULE_WIDTH: i32 = 200;
pub const CAPSULE_HEIGHT: i32 = 30;

use super::context::IslandCtx;

pub trait IslandFeature {
    fn id(&self) -> &'static str;

    /// Higher values are shown first. Views with equal priority are queued
    /// oldest-first and each one is shown for its own timeout.
    fn priority(&self) -> u32 {
        50
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn hover_keep(&self) -> bool {
        false
    }

    fn capsule_class(&self) -> Option<&'static str> {
        None
    }

    fn is_alive(&self) -> bool {
        false
    }

    fn is_popover_open(&self) -> bool {
        false
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget;

    fn tick(&mut self, _ctx: &IslandCtx) {}
    fn on_show(&mut self) {}
    fn on_hide(&mut self) {}
    fn on_click(&mut self) {}
    fn open_badge(&mut self) {
        self.on_click();
    }
}
