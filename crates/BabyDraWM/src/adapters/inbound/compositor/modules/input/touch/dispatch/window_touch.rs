use crate::adapters::inbound::compositor::modules::input::{
    dispatch::{dismiss_popups, raise_and_focus},
    InputContext, MoveState, ResizeState,
};
use common::Action;
use smithay::{
    desktop::Window,
    utils::{Logical, Point, SERIAL_COUNTER},
};

pub(super) fn handle_window_touch_down(
    state: &mut impl InputContext,
    position: Point<f64, Logical>,
) -> bool {
    let serial = SERIAL_COUNTER.next_serial();

    if let Some((window, loc, edge)) = state.window_border_under(position) {
        raise_and_focus(state, &window, serial, false);
        state.update_active_window(Some(&window));
        let size = window.geometry().size;
        *state.move_state_mut() = None;
        *state.resize_state_mut() = Some(ResizeState {
            window,
            initial_window_location: loc,
            initial_window_size: size,
            initial_pointer_location: position,
            edges: edge,
            button: 0,
        });
        return true;
    }

    if let Some((window, location)) = state.window_under(position) {
        dismiss_popups(state);
        raise_and_focus(state, &window, serial, false);
        state.update_active_window(Some(&window));

        if let Some(action) = state.titlebar_action(&window, location, position) {
            apply_titlebar_touch_action(state, &window, location, position, action);
            return true;
        }

        *state.last_titlebar_click_mut() = None;
    }

    false
}

fn apply_titlebar_touch_action(
    state: &mut impl InputContext,
    window: &Window,
    location: Point<i32, Logical>,
    position: Point<f64, Logical>,
    action: Action,
) {
    match action {
        Action::Close => {
            *state.last_titlebar_click_mut() = None;
            state.close_window(window);
        }
        Action::Minimize => {
            *state.last_titlebar_click_mut() = None;
            state.minimize_window(window);
        }
        Action::Maximize => {
            *state.last_titlebar_click_mut() = None;
            state.toggle_maximize(window);
        }
        Action::Move => {
            let now = std::time::Instant::now();
            let is_double_tap = if let Some((last_time, last_pos, ref last_win)) =
                state.last_titlebar_click_mut().take()
            {
                let elapsed = now.duration_since(last_time).as_millis();
                let dx = position.x - last_pos.x;
                let dy = position.y - last_pos.y;
                last_win == window
                    && elapsed <= common::DOUBLE_CLICK_TIMEOUT_MS
                    && (dx * dx + dy * dy) <= common::DOUBLE_CLICK_DISTANCE_SQ
            } else {
                false
            };

            if is_double_tap {
                state.toggle_maximize(window);
            } else {
                *state.last_titlebar_click_mut() = Some((now, position, window.clone()));
                *state.resize_state_mut() = None;
                *state.move_state_mut() = Some(MoveState {
                    window: window.clone(),
                    initial_window_location: location,
                    initial_pointer_location: position,
                    has_dragged: false,
                    button: 0,
                });
            }
        }
    }
}
