use super::super::InputContext;
use common::enums::CursorVisibility;
use smithay::{
    backend::input::{Axis, AxisRelativeDirection, AxisSource, InputBackend, PointerAxisEvent},
    input::pointer::AxisFrame,
};

pub(crate) fn apply_natural_scroll(
    natural_scroll: bool,
    raw_dir: AxisRelativeDirection,
    amount: Option<f64>,
    amount_v120: Option<f64>,
) -> (Option<f64>, Option<f64>, AxisRelativeDirection) {
    let hw_inverted = raw_dir == AxisRelativeDirection::Inverted;
    let should_invert_values = hw_inverted != natural_scroll;

    let (adj_amount, adj_v120) = if should_invert_values {
        (amount.map(|a| -a), amount_v120.map(|v| -v))
    } else {
        (amount, amount_v120)
    };

    let effective_dir = if natural_scroll {
        AxisRelativeDirection::Inverted
    } else {
        AxisRelativeDirection::Identical
    };

    (adj_amount, adj_v120, effective_dir)
}

pub(crate) fn handle_axis<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: PointerAxisEvent<B>,
{
    state.set_cursor_visible(CursorVisibility::Visible);

    let source = event.source();

    let natural_scroll = match source {
        AxisSource::Finger | AxisSource::Continuous => state.touchpad_natural_scroll(),
        AxisSource::Wheel | AxisSource::WheelTilt => state.mouse_natural_scroll(),
    };

    let (_vert_amount, vert_v120, _vert_dir) = apply_natural_scroll(
        natural_scroll,
        event.relative_direction(Axis::Vertical),
        event.amount(Axis::Vertical),
        event.amount_v120(Axis::Vertical),
    );

    let scroll_slots = if let Some(v120) = vert_v120 {
        if v120 != 0.0 {
            v120 / 120.0
        } else {
            0.0
        }
    } else if let Some(amount) = event.amount(Axis::Vertical) {
        amount / common::constants::launcher::SLOT
    } else {
        0.0
    };

    if state.launcher_is_over_panel(state.pointer_location()) {
        if scroll_slots != 0.0 {
            state.launcher_scroll_by(scroll_slots);
        }
        return;
    }

    if state.switcher_is_active() {
        if scroll_slots != 0.0 {
            let direction = if scroll_slots < 0.0 {
                common::enums::SwitcherDirection::Backward
            } else {
                common::enums::SwitcherDirection::Forward
            };
            state.cycle_alt_tab(direction);
        }
        return;
    }

    let (horiz_amount, horiz_v120, horiz_dir) = apply_natural_scroll(
        natural_scroll,
        event.relative_direction(Axis::Horizontal),
        event.amount(Axis::Horizontal),
        event.amount_v120(Axis::Horizontal),
    );

    let (vert_amount, vert_v120, vert_dir) = apply_natural_scroll(
        natural_scroll,
        event.relative_direction(Axis::Vertical),
        event.amount(Axis::Vertical),
        event.amount_v120(Axis::Vertical),
    );

    let mut frame = AxisFrame::new(event.time_msec())
        .source(source)
        .relative_direction(Axis::Horizontal, horiz_dir)
        .relative_direction(Axis::Vertical, vert_dir);

    match (horiz_amount, horiz_v120) {
        (Some(amount), _) => {
            if source == AxisSource::Finger && amount == 0.0 {
                frame = frame.stop(Axis::Horizontal);
            } else {
                frame = frame.value(Axis::Horizontal, amount);
            }
        }
        (None, Some(amount_v120)) => {
            frame = frame.value(Axis::Horizontal, amount_v120 / 8.0);
        }
        (None, None) => {}
    }
    if let Some(amount_v120) = horiz_v120 {
        frame = frame.v120(Axis::Horizontal, amount_v120.round() as i32);
    }

    match (vert_amount, vert_v120) {
        (Some(amount), _) => {
            if source == AxisSource::Finger && amount == 0.0 {
                frame = frame.stop(Axis::Vertical);
            } else {
                frame = frame.value(Axis::Vertical, amount);
            }
        }
        (None, Some(amount_v120)) => {
            frame = frame.value(Axis::Vertical, amount_v120 / 8.0);
        }
        (None, None) => {}
    }
    if let Some(amount_v120) = vert_v120 {
        frame = frame.v120(Axis::Vertical, amount_v120.round() as i32);
    }

    if state.has_pointer() {
        state.pointer_axis(frame);
        state.pointer_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::backend::input::AxisRelativeDirection;

    #[test]
    fn test_apply_natural_scroll_passthrough_when_already_inverted() {
        let (amt, v120, dir) = apply_natural_scroll(
            true,
            AxisRelativeDirection::Inverted,
            Some(-15.0),
            Some(-120.0),
        );
        assert_eq!(amt, Some(-15.0));
        assert_eq!(v120, Some(-120.0));
        assert_eq!(dir, AxisRelativeDirection::Inverted);
    }

    #[test]
    fn test_apply_natural_scroll_software_inverts_when_enabled() {
        let (amt, v120, dir) = apply_natural_scroll(
            true,
            AxisRelativeDirection::Identical,
            Some(15.0),
            Some(120.0),
        );
        assert_eq!(amt, Some(-15.0));
        assert_eq!(v120, Some(-120.0));
        assert_eq!(dir, AxisRelativeDirection::Inverted);
    }

    #[test]
    fn test_apply_natural_scroll_identical_when_disabled() {
        let (amt, v120, dir) = apply_natural_scroll(
            false,
            AxisRelativeDirection::Identical,
            Some(15.0),
            Some(120.0),
        );
        assert_eq!(amt, Some(15.0));
        assert_eq!(v120, Some(120.0));
        assert_eq!(dir, AxisRelativeDirection::Identical);
    }

    #[test]
    fn test_apply_natural_scroll_un_inverts_when_disabled_but_hw_inverted() {
        let (amt, v120, dir) = apply_natural_scroll(
            false,
            AxisRelativeDirection::Inverted,
            Some(-15.0),
            Some(-120.0),
        );
        assert_eq!(amt, Some(15.0));
        assert_eq!(v120, Some(120.0));
        assert_eq!(dir, AxisRelativeDirection::Identical);
    }
}
