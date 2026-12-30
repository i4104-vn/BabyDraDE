use super::coordinator::{Inner, LayoutCoordinator};
use crate::application::ports::WindowReadPort;
use common::constants::topbar::{ISLAND_GAP, ISLAND_RESTORE_DELAY};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::RefCell;

pub(in crate::adapters::inbound::topbar::control) fn active_window_changed(
    last: &RefCell<Option<(String, String)>>,
    reader: &dyn WindowReadPort,
) -> bool {
    let current = reader
        .active_window()
        .map(|window| (window.app_id, window.title));
    let mut last = last.borrow_mut();
    let changed = last.as_ref() != current.as_ref();
    *last = current;
    changed
}

fn projected_left_edge(current_x: f64, current_width: i32, target_width: i32) -> f64 {
    current_x - f64::from(target_width - current_width)
}

fn tray_reaches_island(projected_left: f64, island_right: f64) -> bool {
    projected_left <= island_right + ISLAND_GAP
}

fn island_right_edge(inner: &Inner) -> Option<f64> {
    let measured = inner.island.visible_child().and_then(|child| {
        let (x, _) = child.translate_coordinates(&inner.panel, 0.0, 0.0)?;
        (child.width() > 0).then_some(x + f64::from(child.width()))
    });
    if let Some(right) = measured {
        inner.last_island_right.set(Some(right));
        return Some(right);
    }
    inner.last_island_right.get()
}

fn tray_touches_island(inner: &Inner) -> bool {
    let tray_widget = inner.tray.widget();
    let (tray_x, _) = match tray_widget.translate_coordinates(&inner.panel, 0.0, 0.0) {
        Some(position) => position,
        None => return false,
    };
    let left = projected_left_edge(tray_x, tray_widget.width(), inner.tray.full_width());
    island_right_edge(inner).is_some_and(|right| tray_reaches_island(left, right))
}

pub(super) fn apply_island_visibility(coordinator: &LayoutCoordinator) {
    let inner = &coordinator.inner;
    let hide = inner.expanded.get() && (inner.island_open)() && tray_touches_island(inner);
    if hide == inner.island_hidden.get() {
        return;
    }
    inner.island_hidden.set(hide);
    let generation = inner.island_generation.get().wrapping_add(1);
    inner.island_generation.set(generation);
    if hide {
        inner.island.set_visible(false);
        return;
    }
    let coordinator = coordinator.clone();
    let island = inner.island.clone();
    glib::timeout_add_local_once(ISLAND_RESTORE_DELAY, move || {
        if coordinator.inner.island_generation.get() == generation
            && !coordinator.inner.island_hidden.get()
        {
            island.set_visible(true);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{projected_left_edge, tray_reaches_island};
    use common::constants::topbar::ISLAND_GAP;

    #[test]
    fn projected_left_moves_left_only_when_growing() {
        assert_eq!(projected_left_edge(500.0, 100, 100), 500.0);
        assert_eq!(projected_left_edge(500.0, 100, 160), 440.0);
        assert_eq!(projected_left_edge(500.0, 100, 60), 540.0);
    }

    #[test]
    fn projected_left_handles_zero_and_negative_delta() {
        assert_eq!(projected_left_edge(0.0, 0, 0), 0.0);
        assert_eq!(projected_left_edge(12.5, 30, 10), 32.5);
    }

    #[test]
    fn tray_far_from_island_does_not_reach_it() {
        assert!(!tray_reaches_island(1490.0, 1064.0));
        assert!(!tray_reaches_island(1064.0 + ISLAND_GAP + 0.5, 1064.0));
    }

    #[test]
    fn tray_left_at_island_right_edge_reaches_it() {
        assert!(tray_reaches_island(1000.0, 1064.0));
        assert!(tray_reaches_island(1064.0 + ISLAND_GAP, 1064.0));
    }
}
