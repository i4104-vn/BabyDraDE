use super::{InputContext, MoveState, ResizeState};
use smithay::{
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State as ToplevelState,
    utils::{Logical, Point},
};

pub(crate) fn advance_window_drag<C: InputContext>(
    state: &mut C,
    move_state: &mut MoveState,
    position: Point<f64, Logical>,
) {
    let move_delta = position - move_state.initial_pointer_location;
    let dist_sq = move_delta.x * move_delta.x + move_delta.y * move_delta.y;

    if !move_state.has_dragged && dist_sq < common::DRAG_THRESHOLD_SQ {
        return;
    }

    if !move_state.has_dragged {
        let is_maximized = move_state
            .window
            .toplevel()
            .map(|top| {
                top.current_state()
                    .states
                    .contains(ToplevelState::Maximized)
            })
            .unwrap_or(false);
        if is_maximized {
            let window = move_state.window.clone();
            let saved_size = state.saved_window_size(&window);
            state.unmaximize_window(&window);
            let size = saved_size.unwrap_or_else(|| window.geometry().size);
            let desired = Point::from((
                position.x.round() as i32 - size.w / 2,
                position.y.round() as i32 + common::TITLEBAR_HEIGHT / 2,
            ));
            move_state.initial_window_location =
                desired - Point::from((move_delta.x.round() as i32, move_delta.y.round() as i32));
        }
    }

    move_state.has_dragged = true;
    *state.last_titlebar_click_mut() = None;

    let new_loc = move_state.initial_window_location
        + Point::from((move_delta.x.round() as i32, move_delta.y.round() as i32));
    state
        .space_mut()
        .map_element(move_state.window.clone(), new_loc, false);
}

pub(crate) fn apply_window_resize<C: InputContext>(
    state: &mut C,
    resize_state: &ResizeState,
    position: Point<f64, Logical>,
) {
    let dx = (position.x - resize_state.initial_pointer_location.x).round() as i32;
    let dy = (position.y - resize_state.initial_pointer_location.y).round() as i32;

    let init_loc = resize_state.initial_window_location;
    let init_size = resize_state.initial_window_size;

    let (min_w, min_h, max_w, max_h) = (
        common::WINDOW_MIN_WIDTH,
        common::WINDOW_MIN_HEIGHT,
        i32::MAX,
        i32::MAX,
    );

    let mut new_x = init_loc.x;
    let mut new_y = init_loc.y;
    let mut new_w = init_size.w;
    let mut new_h = init_size.h;

    match true {
        _ if resize_state.resizes_left() => {
            let target_w = (init_size.w - dx).clamp(min_w, max_w);
            new_w = target_w;
            new_x = init_loc.x + (init_size.w - target_w);
        }
        _ if resize_state.resizes_right() => {
            new_w = (init_size.w + dx).clamp(min_w, max_w);
        }
        _ => {}
    }

    match true {
        _ if resize_state.resizes_top() => {
            let target_h = (init_size.h - dy).clamp(min_h, max_h);
            new_h = target_h;
            new_y = init_loc.y + (init_size.h - target_h);
        }
        _ if resize_state.resizes_bottom() => {
            new_h = (init_size.h + dy).clamp(min_h, max_h);
        }
        _ => {}
    }

    if let Some(toplevel) = resize_state.window.toplevel() {
        toplevel.with_pending_state(|pending| {
            pending.states.set(ToplevelState::Resizing);
            pending.size = Some((new_w, new_h).into());
        });
        toplevel.send_configure();
    }

    if new_x != init_loc.x || new_y != init_loc.y {
        state
            .space_mut()
            .map_element(resize_state.window.clone(), (new_x, new_y), false);
    }
}
