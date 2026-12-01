use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{Align, CenterBox, Label};
use ui_kit::icons::get_icon;

use crate::island::{IslandCtx, IslandFeature};

mod animation;

const DISPLAY_DURATION: Duration = Duration::from_secs(5);

/// Greets the signed-in user and triggers the startup drop animation when shown.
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
        100
    }

    fn size(&self) -> (i32, i32) {
        (230, crate::island::CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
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

    fn on_show(&mut self) {
        if !self.animation_started {
            self.animation_started = true;
            animation::schedule(Duration::ZERO);
        }
    }
}
