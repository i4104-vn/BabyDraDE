use crate::adapters::inbound::compositor::modules::input::gestures::WindowIntent;
use crate::adapters::inbound::compositor::modules::input::InputContext;
use crate::adapters::inbound::compositor::modules::input::{TouchEdge, TouchSlotData};
use common::constants::input::{EDGE_CANCEL_ZONE, RETREAT_CANCEL_RATIO, TOUCH_EDGE_SWIPE_ZONE};
use smithay::backend::input::TouchSlot;
use smithay::utils::{Logical, Point};

pub(super) fn edge_at<C: InputContext>(
    state: &C,
    position: Point<f64, Logical>,
) -> Option<TouchEdge> {
    let output = state.space().outputs().next()?;
    let geo = state.space().output_geometry(output)?;
    let left = f64::from(geo.loc.x);
    let top = f64::from(geo.loc.y);
    let right = f64::from(geo.loc.x + geo.size.w);
    let bottom = f64::from(geo.loc.y + geo.size.h);

    if position.x >= left && position.x <= right && position.y >= bottom - TOUCH_EDGE_SWIPE_ZONE {
        return Some(TouchEdge::Bottom);
    }
    if position.y >= top && position.y <= bottom && position.x <= left + TOUCH_EDGE_SWIPE_ZONE {
        return Some(TouchEdge::Left);
    }
    if position.y >= top && position.y <= bottom && position.x >= right - TOUCH_EDGE_SWIPE_ZONE {
        return Some(TouchEdge::Right);
    }
    None
}

pub(super) fn pull_for(
    edge: Option<TouchEdge>,
    start: Point<f64, Logical>,
    current: Point<f64, Logical>,
) -> f64 {
    match edge {
        Some(TouchEdge::Left) => current.x - start.x,
        Some(TouchEdge::Right) => start.x - current.x,
        Some(TouchEdge::Bottom) => start.y - current.y,
        None => 0.0,
    }
}

fn edge_distance<C: InputContext>(
    state: &C,
    position: Point<f64, Logical>,
    edge: TouchEdge,
) -> f64 {
    let Some(output) = state.space().outputs().next() else {
        return f64::INFINITY;
    };
    let Some(geo) = state.space().output_geometry(output) else {
        return f64::INFINITY;
    };
    match edge {
        TouchEdge::Left => position.x - f64::from(geo.loc.x),
        TouchEdge::Right => f64::from(geo.loc.x + geo.size.w) - position.x,
        TouchEdge::Bottom => f64::from(geo.loc.y + geo.size.h) - position.y,
    }
}

fn edge_intent(
    data: &TouchSlotData,
    threshold: f64,
    distance_to_edge: f64,
) -> Option<WindowIntent> {
    let pull = pull_for(data.edge, data.start, data.current);
    if distance_to_edge <= EDGE_CANCEL_ZONE
        || pull < threshold
        || pull < data.max_pull * RETREAT_CANCEL_RATIO
    {
        return None;
    }

    let dx = data.current.x - data.start.x;
    let dy = data.current.y - data.start.y;
    match data.edge? {
        TouchEdge::Bottom if dx.abs() * 2.0 < pull => Some(WindowIntent::ShowDesktop),
        TouchEdge::Left if dy.abs() * 2.0 < pull => Some(WindowIntent::OpenLauncher),
        TouchEdge::Right if dy.abs() * 2.0 < pull => Some(WindowIntent::Back),
        _ => None,
    }
}

pub(super) fn edge_swipe_intent<C: InputContext>(
    state: &C,
    slot: TouchSlot,
    threshold: f64,
) -> Option<WindowIntent> {
    let data = state.touch_gesture().slots.get(&slot)?;
    let edge = data.edge?;
    let distance = edge_distance(state, data.current, edge);
    edge_intent(data, threshold, distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::inbound::compositor::modules::input::TouchEdge;

    fn slot(
        edge: Option<TouchEdge>,
        start: (f64, f64),
        current: (f64, f64),
        max_pull: f64,
    ) -> TouchSlotData {
        TouchSlotData {
            start: Point::from(start),
            current: Point::from(current),
            start_time_ms: 0,
            edge,
            max_pull,
        }
    }

    #[test]
    fn left_edge_pull_opens_the_launcher() {
        let data = slot(Some(TouchEdge::Left), (5.0, 300.0), (200.0, 305.0), 195.0);
        assert_eq!(
            edge_intent(&data, 120.0, 195.0),
            Some(WindowIntent::OpenLauncher)
        );
    }

    #[test]
    fn right_edge_pull_goes_back() {
        let data = slot(
            Some(TouchEdge::Right),
            (1900.0, 300.0),
            (1700.0, 305.0),
            200.0,
        );
        assert_eq!(edge_intent(&data, 120.0, 195.0), Some(WindowIntent::Back));
    }

    #[test]
    fn bottom_edge_pull_shows_the_desktop() {
        let data = slot(
            Some(TouchEdge::Bottom),
            (800.0, 1070.0),
            (805.0, 870.0),
            200.0,
        );
        assert_eq!(
            edge_intent(&data, 120.0, 195.0),
            Some(WindowIntent::ShowDesktop)
        );
    }

    #[test]
    fn edge_intent_cancels_when_finger_returns_to_the_edge() {
        let data = slot(Some(TouchEdge::Left), (5.0, 300.0), (10.0, 300.0), 220.0);
        assert_eq!(edge_intent(&data, 120.0, 10.0), None);
    }

    #[test]
    fn edge_intent_cancels_after_a_large_retreat() {
        let data = slot(Some(TouchEdge::Left), (5.0, 300.0), (130.0, 300.0), 300.0);
        assert_eq!(edge_intent(&data, 120.0, 130.0), None);
    }
}
