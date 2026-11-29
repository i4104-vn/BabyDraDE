use smithay::{
    backend::input::KeyState,
    input::{
        keyboard::{FilterResult, Keycode, KeysymHandle, ModifiersState},
        pointer::{
            AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent,
            GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent,
            GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent,
            MotionEvent as PointerMotionEvent,
        },
        touch::{
            DownEvent as TouchDownEvent, MotionEvent as TouchMotionEvent, UpEvent as TouchUpEvent,
        },
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, Serial},
};

use ime::{EngineId, EngineRegistry, EngineUpdate, MethodId};
use smithay::wayland::text_input::TextInputSeat;

use crate::app::models::runtime::BabydraState;
use crate::shared::ports::SeatSink;

impl SeatSink for BabydraState {
    fn has_keyboard(&self) -> bool {
        self.wayland.seat().get_keyboard().is_some()
    }

    fn keyboard_modifiers(&self) -> ModifiersState {
        match self.wayland.seat().get_keyboard() {
            Some(keyboard) => keyboard.modifier_state(),
            None => {
                tracing::warn!("keyboard input event received but the seat has no keyboard");
                ModifiersState::default()
            }
        }
    }

    fn keyboard_input<T, F>(
        &mut self,
        keycode: Keycode,
        state: KeyState,
        serial: Serial,
        time: u32,
        filter: F,
    ) -> Option<T>
    where
        F: FnOnce(&mut Self, &ModifiersState, KeysymHandle<'_>) -> FilterResult<T>,
    {
        if let Some(keyboard) = self.wayland.seat().get_keyboard() {
            keyboard.input::<T, F>(self, keycode, state, serial, time, filter)
        } else {
            tracing::warn!("keyboard input event received but the seat has no keyboard");
            None
        }
    }

    fn set_keyboard_focus(&mut self, focus: Option<WlSurface>, serial: Serial) {
        if let Some(keyboard) = self.wayland.seat().get_keyboard() {
            keyboard.set_focus(self, focus, serial);
        }
    }

    fn has_pointer(&self) -> bool {
        self.wayland.seat().get_pointer().is_some()
    }

    fn pointer_is_grabbed(&self) -> bool {
        match self.wayland.seat().get_pointer() {
            Some(pointer) => pointer.is_grabbed(),
            None => {
                tracing::warn!("pointer state queried but the seat has no pointer");
                false
            }
        }
    }

    fn pointer_motion(
        &mut self,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &PointerMotionEvent,
    ) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.motion(self, focus, event);
        } else {
            tracing::warn!("pointer motion event received but the seat has no pointer");
        }
    }

    fn pointer_button(&mut self, event: &ButtonEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.button(self, event);
        } else {
            tracing::warn!("pointer button event received but the seat has no pointer");
        }
    }

    fn pointer_axis(&mut self, frame: AxisFrame) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.axis(self, frame);
        } else {
            tracing::warn!("pointer axis event received but the seat has no pointer");
        }
    }

    fn pointer_frame(&mut self) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.frame(self);
        } else {
            tracing::warn!("pointer frame event received but the seat has no pointer");
        }
    }

    fn touch_down(
        &mut self,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &TouchDownEvent,
    ) {
        if let Some(touch) = self.wayland.seat().get_touch() {
            touch.down(self, focus, event);
        }
    }

    fn touch_motion(
        &mut self,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &TouchMotionEvent,
    ) {
        if let Some(touch) = self.wayland.seat().get_touch() {
            touch.motion(self, focus, event);
        }
    }

    fn touch_up(&mut self, event: &TouchUpEvent) {
        if let Some(touch) = self.wayland.seat().get_touch() {
            touch.up(self, event);
        }
    }

    fn touch_cancel(&mut self) {
        if let Some(touch) = self.wayland.seat().get_touch() {
            touch.cancel(self);
        }
    }

    fn touch_frame(&mut self) {
        if let Some(touch) = self.wayland.seat().get_touch() {
            touch.frame(self);
        }
    }

    fn gesture_swipe_begin(&mut self, event: &GestureSwipeBeginEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_swipe_begin(self, event);
        }
    }

    fn gesture_swipe_update(&mut self, event: &GestureSwipeUpdateEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_swipe_update(self, event);
        }
    }

    fn gesture_swipe_end(&mut self, event: &GestureSwipeEndEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_swipe_end(self, event);
        }
    }

    fn gesture_pinch_begin(&mut self, event: &GesturePinchBeginEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_pinch_begin(self, event);
        }
    }

    fn gesture_pinch_update(&mut self, event: &GesturePinchUpdateEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_pinch_update(self, event);
        }
    }

    fn gesture_pinch_end(&mut self, event: &GesturePinchEndEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_pinch_end(self, event);
        }
    }

    fn gesture_hold_begin(&mut self, event: &GestureHoldBeginEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_hold_begin(self, event);
        }
    }

    fn gesture_hold_end(&mut self, event: &GestureHoldEndEvent) {
        if let Some(pointer) = self.wayland.seat().get_pointer() {
            pointer.gesture_hold_end(self, event);
        }
    }

    fn ime_mut(&mut self) -> &mut EngineRegistry {
        &mut self.ime
    }

    fn has_active_text_input(&self) -> bool {
        let handle = self.wayland.seat().text_input().clone();
        let mut found = false;
        handle.with_active_text_input(|_, _| found = true);
        found
    }

    fn apply_ime_update(&mut self, update: EngineUpdate) -> bool {
        let handle = self.wayland.seat().text_input().clone();
        let mut applied = false;
        if update.commit.is_some() || update.delete_before > 0 {
            handle.with_active_text_input(|text_input, _| {
                applied = true;
                if update.delete_before > 0 {
                    text_input.delete_surrounding_text(update.delete_before, 0);
                }
                if let Some(text) = &update.commit {
                    text_input.commit_string(Some(text.clone()));
                }
            });
            if applied {
                handle.done(false);
            }
        }
        !update.forward && applied
    }

    fn toggle_ime_language(&mut self) {
        let next = if self.ime.active_id() == Some(EngineId::VI) {
            EngineId::EN
        } else {
            EngineId::VI
        };
        if self.ime.activate(next).is_ok() {
            self.ime.reset_active();
        }
        tracing::info!("input language switched to {next}");
        crate::app::bridge::publish_ime_state(self);
    }

    fn cycle_ime_method(&mut self) {
        if self.ime.active_id() != Some(EngineId::VI) {
            let _ = self.ime.activate(EngineId::VI);
            tracing::info!("input language switched to {}", EngineId::VI);
            crate::app::bridge::publish_ime_state(self);
            return;
        }
        let current = self
            .ime
            .active()
            .and_then(|engine| engine.active_method())
            .unwrap_or(MethodId::TELEX);
        let next = if current == MethodId::TELEX {
            MethodId::VNI
        } else {
            MethodId::TELEX
        };
        let _ = self.ime.select_method(EngineId::VI, next);
        tracing::info!("typing method switched to {next}");
        crate::app::bridge::publish_ime_state(self);
    }
}
