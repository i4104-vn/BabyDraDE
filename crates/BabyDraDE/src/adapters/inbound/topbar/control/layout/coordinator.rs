use super::super::tray::TrayController;
use super::island::apply_island_visibility;
use crate::application::ports::TopbarReadPort;
use common::constants::topbar::{LAYOUT_HOVER_GRACE, LAYOUT_POLL_INTERVAL};
use common::enums::TrayExpansionState;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::overlay::context_menu;

type Signature = (usize, i32, i32, i32);

pub(super) struct Inner {
    pub(super) tray: TrayController,
    pub(super) container: gtk4::Box,
    pub(super) panel: gtk4::ApplicationWindow,
    pub(super) island: gtk4::Stack,
    pub(super) island_open: Rc<dyn Fn() -> bool>,
    pub(super) pointer_in_tray: Cell<bool>,
    pub(super) expanded: Cell<bool>,
    pub(super) generation: Cell<u64>,
    pub(super) island_generation: Cell<u64>,
    pub(super) island_hidden: Cell<bool>,
    pub(super) last_island_right: Cell<Option<f64>>,
    pub(super) last_target: Cell<Option<i32>>,
    pub(super) last_signature: Cell<Signature>,
    pub(super) was_menu_open: Cell<bool>,
    pub(super) tracking_active_window: Cell<bool>,
    pub(super) reader: Arc<dyn TopbarReadPort>,
    pub(super) last_active_window: RefCell<Option<(String, String)>>,
}

#[derive(Clone)]
pub(in crate::adapters::inbound::topbar::control) struct LayoutCoordinator {
    pub(super) inner: Rc<Inner>,
}

impl LayoutCoordinator {
    pub(in crate::adapters::inbound::topbar::control) fn new(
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
            let changed = super::island::active_window_changed(
                &self.inner.last_active_window,
                self.inner.reader.as_ref(),
            );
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
        apply_island_visibility(self);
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
        if self.inner.last_target.get() != Some(target) {
            self.inner.tray.set_target_width(target);
            self.inner.last_target.set(Some(target));
        }
        apply_island_visibility(self);
    }
}
