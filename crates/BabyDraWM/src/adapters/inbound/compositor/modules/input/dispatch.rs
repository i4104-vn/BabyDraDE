use super::{keyboard, pointer, touch, touchpad};
use crate::adapters::inbound::compositor::modules::input::gestures::WindowIntent;
use crate::adapters::inbound::compositor::ports::{InputContext, WindowControl};
use common::constants::keyboard::KEY_XF86_BACK;
use smithay::{
    backend::input::{InputBackend, InputEvent, KeyState},
    desktop::{layer_map_for_output, PopupManager, Window},
    input::keyboard::{FilterResult, Keycode},
    utils::{Serial, SERIAL_COUNTER},
};

fn is_pointer_event<I: InputBackend>(event: &InputEvent<I>) -> bool {
    matches!(
        event,
        InputEvent::PointerMotion { .. }
            | InputEvent::PointerMotionAbsolute { .. }
            | InputEvent::PointerButton { .. }
            | InputEvent::PointerAxis { .. }
            | InputEvent::GestureSwipeBegin { .. }
            | InputEvent::GestureSwipeUpdate { .. }
            | InputEvent::GestureSwipeEnd { .. }
            | InputEvent::GesturePinchBegin { .. }
            | InputEvent::GesturePinchUpdate { .. }
            | InputEvent::GesturePinchEnd { .. }
            | InputEvent::GestureHoldBegin { .. }
            | InputEvent::GestureHoldEnd { .. }
    )
}

fn with_active_window<C: WindowControl>(
    state: &mut C,
    apply: impl FnOnce(&mut C, &Window),
) -> bool {
    let Some(window) = state.active_window() else {
        return false;
    };
    apply(state, &window);
    true
}

pub(crate) fn raise_and_focus<C: InputContext>(
    state: &mut C,
    window: &Window,
    serial: Serial,
    activate_without_toplevel: bool,
) {
    state.space_mut().raise_element(window, true);
    state.raise_window(window);
    let toplevel = window.toplevel();
    if let Some(toplevel) = toplevel {
        state.set_keyboard_focus(Some(toplevel.wl_surface().clone()), serial);
    }
    if toplevel.is_some() || activate_without_toplevel {
        state.space().elements().for_each(|w| {
            let active = w == window;
            w.set_activated(active);
            if let Some(top) = w.toplevel() {
                top.send_pending_configure();
            }
        });
    }
}

pub(crate) fn dismiss_popups<C: InputContext>(state: &C) {
    for output in state.space().outputs() {
        let layer_map = layer_map_for_output(output);
        for layer in layer_map.layers() {
            let surface = layer.wl_surface();
            for (popup, _) in PopupManager::popups_for_surface(surface) {
                let _ = PopupManager::dismiss_popup(surface, &popup);
            }
        }
    }
}

/// Applies a window intent produced by a gesture, reporting whether it was handled.
pub(crate) fn execute_window_intent<C: InputContext>(state: &mut C, intent: WindowIntent) -> bool {
    match intent {
        WindowIntent::Consumed => true,
        WindowIntent::CycleFocus { forward } => {
            keyboard::cycle_window_focus(state, forward, SERIAL_COUNTER.next_serial())
        }
        WindowIntent::Maximize => with_active_window(state, |s, w| s.toggle_maximize(w)),
        WindowIntent::Minimize => with_active_window(state, |s, w| s.minimize_window(w)),
        WindowIntent::Fullscreen => with_active_window(state, |s, w| s.toggle_fullscreen(w)),
        WindowIntent::Close => with_active_window(state, |s, w| s.close_window(w)),
        WindowIntent::MiddleClick => false,
        WindowIntent::ShowDesktop => state.show_desktop(),
        WindowIntent::OpenLauncher => {
            state.launcher_toggle();
            true
        }
        WindowIntent::Back => synthesize_back_key(state),
    }
}

/// Sends XF86Back to the focused client using the keycode bound in the active keymap.
fn synthesize_back_key<C: InputContext>(state: &mut C) -> bool {
    let serial = SERIAL_COUNTER.next_serial();
    let time = 0;
    let keycode = (8u32..=255).find_map(|raw| {
        let keycode = Keycode::from(raw);
        let matched =
            state.keyboard_input(keycode, KeyState::Released, serial, time, |_, _, handle| {
                FilterResult::Intercept(u32::from(handle.modified_sym()) == KEY_XF86_BACK)
            });
        matched.filter(|matched| *matched).map(|_| keycode)
    });
    let Some(keycode) = keycode else {
        return false;
    };

    state.keyboard_input(keycode, KeyState::Pressed, serial, time, |_, _, _| {
        FilterResult::Forward::<()>
    });
    state.keyboard_input(keycode, KeyState::Released, serial, time, |_, _, _| {
        FilterResult::Forward::<()>
    });
    true
}

/// Routes a compositor input event to the matching keyboard, pointer, touch, or touchpad handler.
pub(crate) fn process_input_event<C: InputContext, I: InputBackend>(
    state: &mut C,
    event: InputEvent<I>,
) where
    I::Device: 'static,
{
    if state.pointer_input_locked() && is_pointer_event(&event) {
        return;
    }

    match event {
        InputEvent::DeviceAdded { mut device } => {
            touchpad::handle_device_added(&mut device);
            state.reload_input_config();
        }
        InputEvent::DeviceRemoved { device } => {
            touchpad::handle_device_removed(&device);
        }
        InputEvent::Keyboard { event, .. } => {
            keyboard::handle_keyboard(state, &event);
        }
        InputEvent::PointerMotion { event, .. } => {
            pointer::handle_pointer_motion(state, &event);
        }
        InputEvent::PointerMotionAbsolute { event, .. } => {
            pointer::handle_absolute_motion(state, &event);
        }
        InputEvent::PointerButton { event, .. } => {
            pointer::handle_pointer_button(state, &event);
        }
        InputEvent::PointerAxis { event, .. } => {
            touchpad::handle_axis(state, &event);
        }
        InputEvent::GestureSwipeBegin { event, .. } => {
            touchpad::handle_swipe_begin(state, &event);
        }
        InputEvent::GestureSwipeUpdate { event, .. } => {
            touchpad::handle_swipe_update(state, &event);
        }
        InputEvent::GestureSwipeEnd { event, .. } => {
            touchpad::handle_swipe_end(state, &event);
        }
        InputEvent::GesturePinchBegin { event, .. } => {
            touchpad::handle_pinch_begin(state, &event);
        }
        InputEvent::GesturePinchUpdate { event, .. } => {
            touchpad::handle_pinch_update(state, &event);
        }
        InputEvent::GesturePinchEnd { event, .. } => {
            touchpad::handle_pinch_end(state, &event);
        }
        InputEvent::GestureHoldBegin { event, .. } => {
            touchpad::handle_hold_begin(state, &event);
        }
        InputEvent::GestureHoldEnd { event, .. } => {
            touchpad::handle_hold_end(state, &event);
        }
        InputEvent::TouchDown { event, .. } => {
            touch::handle_touch_down(state, &event);
        }
        InputEvent::TouchMotion { event, .. } => {
            touch::handle_touch_motion(state, &event);
        }
        InputEvent::TouchUp { event, .. } => {
            touch::handle_touch_up(state, &event);
        }
        InputEvent::TouchCancel { event, .. } => {
            touch::handle_touch_cancel(state, &event);
        }
        InputEvent::TouchFrame { event, .. } => {
            touch::handle_touch_frame(state, event);
        }
        _ => {}
    }
}
