use super::system::{OverlayBridge, SystemActions};
use crate::adapters::inbound::compositor::modules::input::models::ImeChordState;
use crate::adapters::inbound::compositor::modules::window::models::interaction::{
    MoveState, OverlayTouchState, ResizeState, TouchGestureBuffer, TrackpadSwipeBuffer,
};
use common::Action;
use ime::{EngineRegistry, EngineUpdate};
use smithay::{
    backend::input::{KeyState, TouchSlot},
    desktop::{Space, Window},
    input::{
        keyboard::{FilterResult, Keycode, KeysymHandle, ModifiersState},
        pointer::{
            self, AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent,
            GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent,
            GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent,
        },
        touch,
    },
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point, Serial, Size, Transform},
    wayland::shell::wlr_layer::Layer,
};
use std::{collections::HashSet, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaretUnit {
    Character,
    Word,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaretSelection {
    Move,
    Extend,
}

pub(crate) trait QueryText {
    fn insert(&mut self, text: &str);
    fn backspace(&mut self);
    fn delete(&mut self);
    fn delete_word(&mut self);
    fn move_caret(&mut self, direction: i32, unit: CaretUnit, selection: CaretSelection);
    fn home(&mut self, extend: bool);
    fn end(&mut self, extend: bool);
    fn select_all(&mut self);
}

pub(crate) trait WindowControl {
    fn space(&self) -> &Space<Window>;
    fn space_mut(&mut self) -> &mut Space<Window>;
    fn windows(&self) -> &[Window];
    fn active_window(&self) -> Option<Window>;
    fn update_active_window(&self, window: Option<&Window>);
    fn stop_loop(&self);
    fn raise_window(&mut self, window: &Window);
    fn cleanup_windows(&mut self);
    fn unminimize_window(&mut self, window: &Window);
    fn unmaximize_window(&mut self, window: &Window);
    fn close_window(&mut self, window: &Window);
    fn minimize_window(&mut self, window: &Window);
    fn show_desktop(&mut self) -> bool;
    fn toggle_maximize(&mut self, window: &Window);
    fn toggle_fullscreen(&mut self, window: &Window);
    fn focus_window(&mut self, window: Window, serial: Serial);
}

pub(crate) trait HitTestQuery {
    fn window_under(&self, point: Point<f64, Logical>) -> Option<(Window, Point<i32, Logical>)>;
    fn window_border_under(
        &self,
        point: Point<f64, Logical>,
    ) -> Option<(Window, Point<i32, Logical>, ResizeEdge)>;
    fn surface_under(&self, point: Point<f64, Logical>)
        -> Option<(WlSurface, Point<f64, Logical>)>;
    fn layer_under(&self, point: Point<f64, Logical>) -> Option<Layer>;
    fn titlebar_action(
        &self,
        window: &Window,
        location: Point<i32, Logical>,
        point: Point<f64, Logical>,
    ) -> Option<Action>;
    fn saved_window_size(&self, window: &Window) -> Option<Size<i32, Logical>>;
}

pub(crate) trait InteractionBuffer {
    fn move_state_mut(&mut self) -> &mut Option<MoveState>;
    fn resize_state_mut(&mut self) -> &mut Option<ResizeState>;
    fn last_titlebar_click_mut(&mut self) -> &mut Option<(Instant, Point<f64, Logical>, Window)>;
    fn trackpad_swipe(&self) -> Option<&TrackpadSwipeBuffer>;
    fn trackpad_swipe_mut(&mut self) -> &mut Option<TrackpadSwipeBuffer>;
    fn touch_gesture(&self) -> &TouchGestureBuffer;
    fn touch_gesture_mut(&mut self) -> &mut TouchGestureBuffer;
    fn overlay_touch_mut(&mut self) -> &mut Option<OverlayTouchState>;
    fn touch_slots(&self) -> &HashSet<TouchSlot>;
    fn touch_slots_mut(&mut self) -> &mut HashSet<TouchSlot>;
    fn pointer_pressed_buttons(&self) -> &HashSet<u32>;
    fn pointer_pressed_buttons_mut(&mut self) -> &mut HashSet<u32>;
    fn pointer_location(&self) -> Point<f64, Logical>;
    fn set_pointer_location(&mut self, position: Point<f64, Logical>);
    fn set_cursor_visible(&mut self, visible: bool);
    fn pointer_input_locked(&self) -> bool;
    fn touch_transform(&self) -> Option<Transform>;
    fn set_touch_transform(&mut self, transform: Option<Transform>);
}

pub(crate) trait SeatSink {
    fn has_keyboard(&self) -> bool;
    fn keyboard_modifiers(&self) -> ModifiersState;
    fn keyboard_input<T, F>(
        &mut self,
        keycode: Keycode,
        state: KeyState,
        serial: Serial,
        time: u32,
        filter: F,
    ) -> Option<T>
    where
        F: FnOnce(&mut Self, &ModifiersState, KeysymHandle<'_>) -> FilterResult<T>;
    fn set_keyboard_focus(&mut self, focus: Option<WlSurface>, serial: Serial);
    fn has_pointer(&self) -> bool;
    fn pointer_is_grabbed(&self) -> bool;
    fn pointer_motion(
        &mut self,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &pointer::MotionEvent,
    );
    fn pointer_button(&mut self, event: &ButtonEvent);
    fn pointer_axis(&mut self, frame: AxisFrame);
    fn pointer_frame(&mut self);
    fn touch_down(
        &mut self,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &touch::DownEvent,
    );
    fn touch_motion(
        &mut self,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &touch::MotionEvent,
    );
    fn touch_up(&mut self, event: &touch::UpEvent);
    fn touch_cancel(&mut self);
    fn touch_frame(&mut self);
    fn gesture_swipe_begin(&mut self, event: &GestureSwipeBeginEvent);
    fn gesture_swipe_update(&mut self, event: &GestureSwipeUpdateEvent);
    fn gesture_swipe_end(&mut self, event: &GestureSwipeEndEvent);
    fn gesture_pinch_begin(&mut self, event: &GesturePinchBeginEvent);
    fn gesture_pinch_update(&mut self, event: &GesturePinchUpdateEvent);
    fn gesture_pinch_end(&mut self, event: &GesturePinchEndEvent);
    fn gesture_hold_begin(&mut self, event: &GestureHoldBeginEvent);
    fn gesture_hold_end(&mut self, event: &GestureHoldEndEvent);
    fn ime_mut(&mut self) -> &mut EngineRegistry;
    fn ime_chord_mut(&mut self) -> &mut ImeChordState;
    fn has_active_text_input(&self) -> bool;
    fn sync_ime_bypass(&mut self);
    fn apply_ime_update(&mut self, update: EngineUpdate) -> bool;
    fn toggle_ime_language(&mut self);
}

pub(crate) trait InputContext:
    WindowControl + HitTestQuery + InteractionBuffer + SystemActions + OverlayBridge + SeatSink
{
}

impl<T> InputContext for T where
    T: WindowControl + HitTestQuery + InteractionBuffer + SystemActions + OverlayBridge + SeatSink
{
}
