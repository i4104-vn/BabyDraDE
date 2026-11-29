
use smithay::{
    backend::input::{InputBackend, InputEvent},
    utils::SERIAL_COUNTER,
};

use crate::modules::input::gestures::WindowIntent;
use crate::shared::ports::InputContext;

use super::{keyboard, pointer, touch, touchpad};

pub(crate) fn execute_window_intent<C: InputContext>(state: &mut C, intent: WindowIntent) -> bool {
    match intent {
        WindowIntent::Consumed => true,
        WindowIntent::CycleFocus { forward } => {
            keyboard::cycle_window_focus(state, forward, SERIAL_COUNTER.next_serial())
        }
        WindowIntent::Maximize => {
            if let Some(window) = state.active_window() {
                state.toggle_maximize(&window);
                true
            } else {
                false
            }
        }
        WindowIntent::Minimize => {
            if let Some(window) = state.active_window() {
                state.minimize_window(&window);
                true
            } else {
                false
            }
        }
        WindowIntent::Fullscreen => {
            if let Some(window) = state.active_window() {
                state.toggle_fullscreen(&window);
                true
            } else {
                false
            }
        }
        WindowIntent::Close => {
            if let Some(window) = state.active_window() {
                state.close_window(&window);
                true
            } else {
                false
            }
        }
        WindowIntent::MiddleClick => false,
    }
}

pub(crate) fn process_input_event<C: InputContext, I: InputBackend>(
    state: &mut C,
    event: InputEvent<I>,
) where
    I::Device: 'static,
{
    match event {
        InputEvent::DeviceAdded { mut device } => {
            touchpad::handle_device_added(&mut device);
            state.reload_input_config();
        }
        InputEvent::DeviceRemoved { device } => {
            touchpad::handle_device_removed(&device);
        }
        InputEvent::Keyboard { event, .. } => {
            keyboard::handle_keyboard(state, event);
        }
        InputEvent::PointerMotion { event, .. } => {
            pointer::handle_pointer_motion(state, event);
        }
        InputEvent::PointerMotionAbsolute { event, .. } => {
            pointer::handle_absolute_motion(state, event);
        }
        InputEvent::PointerButton { event, .. } => {
            pointer::handle_pointer_button(state, event);
        }
        InputEvent::PointerAxis { event, .. } => {
            touchpad::handle_axis(state, event);
        }
        InputEvent::GestureSwipeBegin { event, .. } => {
            touchpad::handle_swipe_begin(state, event);
        }
        InputEvent::GestureSwipeUpdate { event, .. } => {
            touchpad::handle_swipe_update(state, event);
        }
        InputEvent::GestureSwipeEnd { event, .. } => {
            touchpad::handle_swipe_end(state, event);
        }
        InputEvent::GesturePinchBegin { event, .. } => {
            touchpad::handle_pinch_begin(state, event);
        }
        InputEvent::GesturePinchUpdate { event, .. } => {
            touchpad::handle_pinch_update(state, event);
        }
        InputEvent::GesturePinchEnd { event, .. } => {
            touchpad::handle_pinch_end(state, event);
        }
        InputEvent::GestureHoldBegin { event, .. } => {
            touchpad::handle_hold_begin(state, event);
        }
        InputEvent::GestureHoldEnd { event, .. } => {
            touchpad::handle_hold_end(state, event);
        }
        InputEvent::TouchDown { event, .. } => {
            touch::handle_touch_down(state, event);
        }
        InputEvent::TouchMotion { event, .. } => {
            touch::handle_touch_motion(state, event);
        }
        InputEvent::TouchUp { event, .. } => {
            touch::handle_touch_up(state, event);
        }
        InputEvent::TouchCancel { event, .. } => {
            touch::handle_touch_cancel(state, event);
        }
        InputEvent::TouchFrame { event, .. } => {
            touch::handle_touch_frame(state, event);
        }
        _ => {}
    }
}
