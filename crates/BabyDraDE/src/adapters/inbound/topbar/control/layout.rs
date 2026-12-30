use super::tray::TrayController;
use crate::application::ports::{TopbarReadPort, WindowReadPort};
use common::constants::topbar::{
    ISLAND_GAP, ISLAND_RESTORE_DELAY, LAYOUT_HOVER_GRACE, LAYOUT_POLL_INTERVAL,
};
use common::enums::TrayExpansionState;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::overlay::context_menu;

fn projected_left_edge(current_x: f64, current_width: i32, target_width: i32) -> f64 {
    current_x - f64::from(target_width - current_width)
}

pub(super) fn active_window_changed(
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

fn tray_reaches_island(projected_left: f64, island_right: f64) -> bool {
    projected_left <= island_right + ISLAND_GAP
}

type Signature = (usize, i32, i32, i32);

struct Inner {
    tray: TrayController,
    container: gtk4::Box,
    panel: gtk4::ApplicationWindow,
    island: gtk4::Stack,
    island_open: Rc<dyn Fn() -> bool>,
    pointer_in_tray: Cell<bool>,
    expanded: Cell<bool>,
    generation: Cell<u64>,
    island_generation: Cell<u64>,
    island_hidden: Cell<bool>,
    last_island_right: Cell<Option<f64>>,
    last_target: Cell<Option<i32>>,
    last_signature: Cell<Signature>,
    was_menu_open: Cell<bool>,
    tracking_active_window: Cell<bool>,
    reader: Arc<dyn TopbarReadPort>,
    last_active_window: RefCell<Option<(String, String)>>,
}

#[derive(Clone)]
pub(super) struct LayoutCoordinator {
    inner: Rc<Inner>,
}

impl LayoutCoordinator {
    pub(super) fn new(
        tray: TrayController,
        container: gtk4::Box,
        panel: gtk4::ApplicationWindow,
        island: gtk4::Stack,
        island_open: Rc<dyn Fn() -> bool>,
        reader: Arc<dyn TopbarReadPort>,
    ) -> Rc<Self> {
        let tray_widget = tray.widget().clone();
        let inner = Rc::new(Inner {
            tray,
            container,
            panel,
            island,
            island_open,
            pointer_in_tray: Cell::new(false),
            expanded: Cell::new(false),
            generation: Cell::new(0),
            island_generation: Cell::new(0),
            island_hidden: Cell::new(false),
            last_island_right: Cell::new(None),
            last_target: Cell::new(None),
            last_signature: Cell::new((usize::MAX, -1, -1, -1)),
            was_menu_open: Cell::new(false),
            tracking_active_window: Cell::new(false),
            reader,
            last_active_window: RefCell::new(None),
        });
        let coordinator = Rc::new(Self { inner });
        let motion = gtk4::EventControllerMotion::new();
        {
            let coordinator = coordinator.clone();
            motion.connect_enter(move |_, _, _| coordinator.enter());
        }
        {
            let coordinator = coordinator.clone();
            motion.connect_leave(move |_| coordinator.leave());
        }
        tray_widget.add_controller(motion);
        let coordinator_for_poll = coordinator.clone();
        glib::timeout_add_local(LAYOUT_POLL_INTERVAL, move || {
            coordinator_for_poll.poll();
            glib::ControlFlow::Continue
        });
        coordinator
    }

    fn enter(&self) {
        self.bump_generation();
        self.inner.pointer_in_tray.set(true);
        self.set_expanded(TrayExpansionState::Expanded);
    }

    fn leave(&self) {
        self.inner.pointer_in_tray.set(false);
        self.schedule_collapse();
    }

    fn bump_generation(&self) {
        self.inner
            .generation
            .set(self.inner.generation.get().wrapping_add(1));
    }

    fn schedule_collapse(&self) {
        let generation = self.inner.generation.get().wrapping_add(1);
        self.inner.generation.set(generation);
        let coordinator = self.clone();
        glib::timeout_add_local_once(LAYOUT_HOVER_GRACE, move || {
            if coordinator.inner.generation.get() == generation
                && !coordinator.inner.pointer_in_tray.get()
                && !context_menu::any_open()
            {
                coordinator.set_expanded(TrayExpansionState::Compact);
            }
        });
    }

    fn poll(&self) {
        let menu_open = context_menu::any_open();
        let needs_tracking = menu_open || self.inner.expanded.get();
        if needs_tracking {
            let changed =
                active_window_changed(&self.inner.last_active_window, self.inner.reader.as_ref());
            if self.inner.tracking_active_window.get() && changed {
                context_menu::dismiss_all();
                self.inner.pointer_in_tray.set(false);
                self.bump_generation();
                self.set_expanded(TrayExpansionState::Compact);
            }
            self.inner.tracking_active_window.set(true);
        } else {
            self.inner.tracking_active_window.set(false);
        }
        let menu_open = context_menu::any_open();
        if menu_open != self.inner.was_menu_open.get() {
            self.inner.was_menu_open.set(menu_open);
            if menu_open {
                self.bump_generation();
                self.set_expanded(TrayExpansionState::Expanded);
            } else if !self.inner.pointer_in_tray.get() {
                self.schedule_collapse();
            }
        }
        if self.inner.expanded.get() {
            let signature = self.signature();
            if signature != self.inner.last_signature.get() {
                self.inner.last_signature.set(signature);
                self.recompute();
            }
        }
        self.apply_island();
    }

    fn signature(&self) -> Signature {
        (
            self.inner.tray.icon_count(),
            self.inner.tray.full_width(),
            self.inner.tray.compact_width(),
            self.container_width(),
        )
    }

    fn container_width(&self) -> i32 {
        let request = self.inner.container.width_request();
        if request > 0 {
            request
        } else {
            self.inner.container.width()
        }
    }

    fn set_expanded(&self, state: TrayExpansionState) {
        self.inner
            .expanded
            .set(matches!(state, TrayExpansionState::Expanded));
        self.inner.last_signature.set(self.signature());
        self.recompute();
    }

    fn recompute(&self) {
        let target = if self.inner.expanded.get() {
            self.inner.tray.full_width()
        } else {
            self.inner.tray.compact_width()
        };
        self.apply_tray_width(target);
        self.apply_island();
    }

    fn apply_tray_width(&self, target: i32) {
        if self.inner.last_target.get() != Some(target) {
            self.inner.tray.set_target_width(target);
            self.inner.last_target.set(Some(target));
        }
    }

    fn island_right_edge(&self) -> Option<f64> {
        let measured = self.inner.island.visible_child().and_then(|child| {
            let (x, _) = child.translate_coordinates(&self.inner.panel, 0.0, 0.0)?;
            (child.width() > 0).then_some(x + f64::from(child.width()))
        });
        if let Some(right) = measured {
            self.inner.last_island_right.set(Some(right));
            return Some(right);
        }
        self.inner.last_island_right.get()
    }

    fn tray_touches_island(&self) -> bool {
        let tray_widget = self.inner.tray.widget();
        let (tray_x, _) = match tray_widget.translate_coordinates(&self.inner.panel, 0.0, 0.0) {
            Some(position) => position,
            None => return false,
        };
        let left = projected_left_edge(tray_x, tray_widget.width(), self.inner.tray.full_width());
        self.island_right_edge()
            .is_some_and(|right| tray_reaches_island(left, right))
    }

    fn apply_island(&self) {
        let hide =
            self.inner.expanded.get() && (self.inner.island_open)() && self.tray_touches_island();
        if hide == self.inner.island_hidden.get() {
            return;
        }
        self.inner.island_hidden.set(hide);
        let generation = self.inner.island_generation.get().wrapping_add(1);
        self.inner.island_generation.set(generation);
        if hide {
            self.inner.island.set_visible(false);
            return;
        }
        let coordinator = self.clone();
        let island = self.inner.island.clone();
        glib::timeout_add_local_once(ISLAND_RESTORE_DELAY, move || {
            if coordinator.inner.island_generation.get() == generation
                && !coordinator.inner.island_hidden.get()
            {
                island.set_visible(true);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
