use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{Align, CenterBox, Label};
use ui_kit::icons::get_icon;

use crate::island::{IslandCtx, IslandFeature};

mod animation;

const DISPLAY_DURATION: Duration = Duration::from_secs(5);
const ANIMATION_DELAY: Duration = Duration::from_secs(1);

/// Greets the signed-in user before handing off to the startup animation.
pub struct WelcomeFeature {
    started_at: Option<Instant>,
    animation_started: bool,
}

impl WelcomeFeature {
    pub fn new() -> Self {
        Self {
            started_at: None,
            animation_started: false,
        }
    }

    fn maybe_schedule_animation(&mut self) {
        let elapsed = self.started_at.map(|started| started.elapsed());
        if !self.animation_started && elapsed.is_some_and(|duration| duration >= DISPLAY_DURATION) {
            self.animation_started = true;
            animation::schedule(ANIMATION_DELAY);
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
        100
    }

    fn size(&self) -> (i32, i32) {
        (230, crate::island::CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        self.started_at = Some(Instant::now());
        ctx.override_show_for(DISPLAY_DURATION);

        let content = CenterBox::builder()
            .css_classes(["notch-content", "welcome-notch"])
            .hexpand(true)
            .build();
        let logo = get_icon("logo", 16);
        logo.set_margin_start(4);
        content.set_start_widget(Some(&logo));

        let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
        let greeting = Label::builder()
            .label(format!("Hi, {user}"))
            .halign(Align::Center)
            .css_classes(["island-title", "notch-player-text"])
            .build();
        content.set_center_widget(Some(&greeting));

        // An empty end child keeps the greeting centered while the logo remains left aligned.
        let spacer = gtk4::Box::builder().width_request(20).build();
        content.set_end_widget(Some(&spacer));
        content.upcast()
    }

    fn tick(&mut self, ctx: &IslandCtx) {
        if !ctx.is_current() {
            self.maybe_schedule_animation();
        }
    }

    fn on_hide(&mut self) {
        self.maybe_schedule_animation();
    }
}
