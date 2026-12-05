use std::cell::{Cell, RefCell};

use std::rc::Rc;

use std::time::Duration;

use gtk4::glib;

use gtk4::prelude::*;

use super::tray::TrayController;

const HOVER_GRACE: Duration = Duration::from_millis(150);

<<<<<<< HEAD
const POLL_INTERVAL: Duration = Duration::from_millis(500);
=======
const POLL_INTERVAL: Duration = Duration::from_millis(1000);
>>>>>>> refs/remotes/origin/main

const ISLAND_RESTORE_DELAY: Duration = Duration::from_millis(200);

const ISLAND_GAP: f64 = 4.0;

thread_local! {
    static LAST_ACTIVE_WINDOW: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

fn active_window_changed() -> bool {
    let current = services::system::get_active_window().map(|info| (info.app_id, info.title));
    LAST_ACTIVE_WINDOW.with(|last| {
        let mut last = last.borrow_mut();
        let changed = last.as_ref() != current.as_ref();
        *last = current;
        changed
    })
}

fn projected_left_edge(current_x: f64, current_width: i32, target_width: i32) -> f64 {
    current_x - (target_width - current_width) as f64
}

type Signature = (usize, i32, i32, i32);

struct Inner {
    tray: TrayController,
    container: gtk4::Box,
    panel: gtk4::ApplicationWindow,
    island: gtk4::Widget,
    island_open: Rc<dyn Fn() -> bool>,
    pointer_in_tray: Cell<bool>,
    expanded: Cell<bool>,
    generation: Cell<u64>,
    island_generation: Cell<u64>,
    island_hidden: Cell<bool>,
    last_target: Cell<Option<i32>>,
    last_signature: Cell<Signature>,
    was_menu_open: Cell<bool>,
    tracking_active_window: Cell<bool>,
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
        island: gtk4::Widget,
        island_open: Rc<dyn Fn() -> bool>,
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
            last_target: Cell::new(None),
            last_signature: Cell::new((usize::MAX, -1, -1, -1)),
            was_menu_open: Cell::new(false),
            tracking_active_window: Cell::new(false),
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
        glib::timeout_add_local(POLL_INTERVAL, move || {
            coordinator_for_poll.poll();
            glib::ControlFlow::Continue
        });
        coordinator
    }

    fn enter(&self) {
        self.bump_generation();
        self.inner.pointer_in_tray.set(true);
        self.set_expanded(true);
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
        glib::timeout_add_local_once(HOVER_GRACE, move || {
            if coordinator.inner.generation.get() == generation
                && !coordinator.inner.pointer_in_tray.get()
                && !ui_kit::overlay::context_menu::any_open()
            {
                coordinator.set_expanded(false);
            }
        });
    }

    fn poll(&self) {
        let menu_open = ui_kit::overlay::context_menu::any_open();
        let needs_tracking = menu_open || self.inner.expanded.get();
        if needs_tracking {
            let changed = active_window_changed();
            if self.inner.tracking_active_window.get() && changed {
                ui_kit::overlay::context_menu::dismiss_all();
                self.inner.pointer_in_tray.set(false);
                self.bump_generation();
                self.set_expanded(false);
            }
            self.inner.tracking_active_window.set(true);
        } else {
            self.inner.tracking_active_window.set(false);
        }
        let menu_open = ui_kit::overlay::context_menu::any_open();
        if menu_open != self.inner.was_menu_open.get() {
            self.inner.was_menu_open.set(menu_open);
            if menu_open {
                self.bump_generation();
                self.set_expanded(true);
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

    fn set_expanded(&self, expanded: bool) {
        self.inner.expanded.set(expanded);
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

    fn tray_touches_island(&self) -> bool {
        let tray_widget = self.inner.tray.widget();
        let (tray_x, _) = match tray_widget.translate_coordinates(&self.inner.panel, 0.0, 0.0) {
            Some(position) => position,
            None => return false,
        };
        let left = projected_left_edge(tray_x, tray_widget.width(), self.inner.tray.full_width());
        let (island_x, _) =
            match self
                .inner
                .island
                .translate_coordinates(&self.inner.panel, 0.0, 0.0)
            {
                Some(position) => position,
                None => return false,
            };
        let island_right = island_x + self.inner.island.width() as f64;
        left <= island_right + ISLAND_GAP
    }

    fn apply_island(&self) {
        let hide = self.inner.expanded.get()
            && (self.inner.island_open)()
            && (self.inner.island_hidden.get() || self.tray_touches_island());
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
}
