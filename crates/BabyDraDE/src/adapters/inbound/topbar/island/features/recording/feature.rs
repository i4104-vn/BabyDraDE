use super::{controller, service, ui};
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::{DesktopPort, RecordingPort};
use crate::domain::island::RecordingState;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui::{RecordingCapsuleWidget, RecordingPopover};

use common::constants::island::{RECORDING_POPUP_DURATION, RECORDING_PRIORITY};

pub struct RecordingFeature {
    capsule: RecordingCapsuleWidget,
    popover: Rc<RefCell<Option<RecordingPopover>>>,
    state: Rc<RefCell<RecordingState>>,
    was_recording: bool,
    recording: Arc<dyn RecordingPort>,
    desktop: Arc<dyn DesktopPort>,
}

impl RecordingFeature {
    pub fn new(recording: Arc<dyn RecordingPort>, desktop: Arc<dyn DesktopPort>) -> Self {
        Self {
            capsule: RecordingCapsuleWidget::new(recording.clone()),
            popover: Rc::new(RefCell::new(None)),
            state: service::spawn_recording_polling(recording.clone()),
            was_recording: false,
            recording,
            desktop,
        }
    }
}

impl IslandFeature for RecordingFeature {
    fn id(&self) -> &'static str {
        "recording"
    }

    fn priority(&self) -> u32 {
        RECORDING_PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn hover_keep(&self) -> bool {
        true
    }

    fn is_alive(&self) -> bool {
        self.state.borrow().is_recording() || self.is_popover_open()
    }

    fn is_popover_open(&self) -> bool {
        self.popover
            .borrow()
            .as_ref()
            .is_some_and(|p| p.is_visible())
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        let recording = self.recording.clone();
        let popover =
            RecordingPopover::new(&ctx.capsule(), recording.clone(), self.desktop.clone());
        let popover_rc = self.popover.clone();
        let state = self.state.clone();

        let key_popover = popover_rc.clone();
        let ctx_for_keys = ctx.clone();
        let recording_for_keys = recording.clone();
        ctx.attach_keyboard(&popover.popover, &popover.popover_box, move || {
            controller::create_keyboard_controller(
                key_popover.clone(),
                ctx_for_keys.clone(),
                recording_for_keys.clone(),
            )
        });

        let ctx_for_closed = ctx.clone();
        let recording_for_closed = recording.clone();
        popover.popover.connect_closed(move |_| {
            if !state.borrow().is_recording() && !recording_for_closed.is_recording() {
                ctx_for_closed.release_override();
                ctx_for_closed.hide();
                ctx_for_closed.tick();
            }
        });

        let popover_for_trigger = popover_rc.clone();
        let ctx_for_trigger = ctx.clone();
        let recording_for_trigger = recording.clone();
        ctx.on_trigger(move || {
            let Some(popover) = popover_for_trigger.borrow().as_ref().cloned() else {
                return;
            };
            if popover.is_visible() {
                popover.popdown();
                if !recording_for_trigger.is_recording() {
                    ctx_for_trigger.release_override();
                    ctx_for_trigger.hide();
                    ctx_for_trigger.tick();
                }
                return;
            }
            ctx_for_trigger.dismiss_popovers();
            ctx_for_trigger.override_show_for(RECORDING_POPUP_DURATION);
            ctx_for_trigger.tick();
            if !recording_for_trigger.is_recording() {
                popover.reset_to_config();
            }
            if popover.root().is_some() {
                popover.popup_when_ready();
            }
        });

        self.popover.replace(Some(popover));
        self.capsule.container.clone().upcast()
    }

    fn on_click(&mut self) {
        let Some(popover) = self.popover.borrow().as_ref().cloned() else {
            return;
        };
        if popover.is_visible() {
            popover.popdown();
        } else {
            if !self.recording.is_recording() {
                popover.reset_to_config();
            } else {
                popover.update_data(&self.state.borrow());
            }
            popover.popup();
        }
    }

    fn tick(&mut self, ctx: &IslandCtx) {
        let is_recording = self.recording.is_recording();
        let mut state = self.state.borrow().clone();
        if !is_recording {
            state.status = common::enums::RecordingStatus::Idle;
        }

        if self.is_popover_open() {
            ctx.override_show_for(RECORDING_POPUP_DURATION);
        }
        if let Some(popover) = self.popover.borrow().as_ref() {
            if popover.is_visible() {
                popover.update_data(&state);
            }
        }

        if state.is_recording() {
            ctx.show();
            let elapsed = state.elapsed_secs;
            let time = if elapsed >= 3600 {
                format!(
                    "{:02}:{:02}:{:02}",
                    elapsed / 3600,
                    (elapsed % 3600) / 60,
                    elapsed % 60
                )
            } else {
                format!("{:02}:{:02}", elapsed / 60, elapsed % 60)
            };
            let timer_text = if state.is_paused() {
                format!("PAUSED {time}")
            } else {
                time
            };
            self.capsule.update_timer(&timer_text);
            self.was_recording = true;
        } else if self.was_recording {
            self.capsule.update_timer("00:00");
            if let Some(popover) = self.popover.borrow().as_ref() {
                popover.reset_to_config();
            }
            if !self.is_popover_open() {
                ctx.override_show_for(Duration::from_secs(3));
            }
            self.was_recording = false;
        }
    }
}
