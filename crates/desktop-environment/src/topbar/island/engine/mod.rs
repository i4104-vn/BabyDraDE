pub use context::IslandCtx;
pub use feature::{IslandFeature, CAPSULE_HEIGHT, CAPSULE_WIDTH, PLAYER_CAPSULE_WIDTH};
use gtk4::prelude::*;
pub use handle::IslandViewHandle;
use handle::ViewState;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Instant;
mod arbitration;
mod builder;
mod context;
mod feature;
mod handle;

pub(crate) struct ViewRecord {
    pub(crate) feature: Rc<RefCell<dyn IslandFeature>>,
    pub(crate) container: gtk4::Box,
    pub(crate) state: Rc<ViewState>,
}

pub struct IslandEngine {
    pub(crate) root: gtk4::Box,
    pub(crate) capsule: gtk4::Box,
    content: gtk4::Box,
    left_bracket: gtk4::Label,
    right_bracket: gtk4::Label,
    self_weak: Weak<RefCell<IslandEngine>>,
    pub(crate) views: Vec<ViewRecord>,
    pub(crate) displayed: Option<usize>,
    pub(crate) displayed_class: Option<&'static str>,
    pub(crate) hovered: Cell<bool>,
    pub(crate) animating: Cell<bool>,
    pub(crate) last_size: Cell<Option<(i32, i32)>>,
}

impl IslandEngine {
    pub fn new() -> Self {
        let shell = builder::build();
        Self {
            root: shell.root,
            capsule: shell.capsule,
            content: shell.content,
            left_bracket: shell.left_bracket,
            right_bracket: shell.right_bracket,
            self_weak: Weak::new(),
            views: Vec::new(),
            displayed: None,
            displayed_class: None,
            hovered: shell.hovered,
            animating: Cell::new(false),
            last_size: Cell::new(None),
        }
    }

    pub(crate) fn set_self_weak(&mut self, weak: Weak<RefCell<IslandEngine>>) {
        self.self_weak = weak;
    }

    pub fn root(&self) -> gtk4::Box {
        self.root.clone()
    }

    pub fn capsule(&self) -> gtk4::Box {
        self.capsule.clone()
    }

    pub fn register_feature<F: IslandFeature + 'static>(
        &mut self,
        mut feature: F,
    ) -> IslandViewHandle {
        let state = Rc::new(ViewState::default());
        let handle = IslandViewHandle {
            state: state.clone(),
        };
        let ctx = IslandCtx::new(
            self.capsule.clone(),
            handle.clone(),
            self.self_weak.clone(),
            feature.id(),
            false,
            false,
        );
        let widget = feature.build(&ctx);

        let container = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .halign(gtk4::Align::Fill)
            .hexpand(true)
            .visible(false)
            .build();
        container.append(&widget);
        self.content.append(&container);
        self.views.push(ViewRecord {
            feature: Rc::new(RefCell::new(feature)),
            container,
            state,
        });
        handle
    }

    pub fn handle_click(&mut self) {
        if let Some(index) = self.displayed {
            if let Some(view) = self.views.get_mut(index) {
                view.feature.borrow_mut().on_click();
            }
        }
    }

    pub fn tick(&mut self, engine_rc: &Rc<RefCell<IslandEngine>>) {
        let now = Instant::now();
        let hovered = self.hovered.get();
        let alive_count = arbitration::refresh_requests(&self.views, now, hovered);

        for (index, view) in self.views.iter().enumerate() {
            let ctx = IslandCtx::new(
                self.capsule.clone(),
                IslandViewHandle {
                    state: view.state.clone(),
                },
                self.self_weak.clone(),
                view.feature.borrow().id(),
                self.displayed == Some(index),
                hovered,
            );
            if let Ok(mut feature) = view.feature.try_borrow_mut() {
                feature.tick(&ctx);
            }
        }

        let show_brackets = alive_count > 1;
        if self.left_bracket.is_visible() != show_brackets {
            self.left_bracket.set_visible(show_brackets);
            self.right_bracket.set_visible(show_brackets);
        }

        if !self.animating.get() {
            if let Some(index) = self.displayed {
                let size = self.views[index].feature.borrow().size();
                if self.last_size.get() != Some(size) {
                    self.capsule.set_size_request(size.0, size.1);
                    self.last_size.set(Some(size));
                }
            }
        }

        let winner = arbitration::select_winner(&self.views, now);
        if winner == self.displayed {
            return;
        }
        self.animating.set(false);
        self.last_size.set(None);
        super::ui::transition::apply_transition(self, winner, engine_rc);
    }
}

impl Default for IslandEngine {
    fn default() -> Self {
        Self::new()
    }
}
