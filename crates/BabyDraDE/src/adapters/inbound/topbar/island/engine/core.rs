use super::arbitration;
use super::context::IslandCtx;
use super::feature::IslandFeature;
use super::handle::IslandViewHandle;
use crate::domain::island::{current_seq, ViewState};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Instant;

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
    manual: Option<usize>,
    manual_seq: u64,
}

impl IslandEngine {
    pub fn new() -> Self {
        let shell = build_shell();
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
            manual: None,
            manual_seq: 0,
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
        let hover = if hovered {
            common::enums::HoverState::Hovered
        } else {
            common::enums::HoverState::Idle
        };
        arbitration::refresh_requests(&self.views, now, hover);

        for view in self.views.iter() {
            let ctx = IslandCtx::new(
                self.capsule.clone(),
                IslandViewHandle {
                    state: view.state.clone(),
                },
                self.self_weak.clone(),
                view.feature.borrow().id(),
            );
            if let Ok(mut feature) = view.feature.try_borrow_mut() {
                feature.tick(&ctx);
            }
        }

        let stack = arbitration::ordered_requests(&self.views);
        self.sync_brackets(stack.len() > 1);
        self.clear_stale_manual(&stack);
        let winner = self.manual.or_else(|| stack.first().copied());

        if !self.animating.get() {
            if let Some(index) = self.displayed {
                let size = self.views[index].feature.borrow().size();
                if self.last_size.get() != Some(size) {
                    self.capsule.set_size_request(size.0, size.1);
                    self.last_size.set(Some(size));
                }
            }
        }

        if winner == self.displayed {
            return;
        }
        self.animating.set(false);
        self.last_size.set(None);
        crate::adapters::inbound::topbar::island::ui::transition::apply_transition(
            self, winner, engine_rc,
        );
    }

    pub(crate) fn cycle_stack(
        &mut self,
        direction: i32,
        engine_rc: &Rc<RefCell<IslandEngine>>,
    ) -> bool {
        if direction == 0 || self.displayed.is_none() {
            return false;
        }

        let stack = arbitration::ordered_requests(&self.views);
        if stack.len() < 2 {
            return false;
        }

        let current = self.manual.or(self.displayed);
        let position = current
            .and_then(|index| stack.iter().position(|&candidate| candidate == index))
            .unwrap_or(0);
        let len = stack.len() as i32;
        let next = (position as i32 + direction).rem_euclid(len) as usize;
        let target = stack[next];

        self.manual = Some(target);
        self.manual_seq = current_seq();
        self.sync_brackets(true);

        if self.displayed == Some(target) {
            return true;
        }

        self.animating.set(false);
        self.last_size.set(None);
        crate::adapters::inbound::topbar::island::ui::transition::apply_transition(
            self,
            Some(target),
            engine_rc,
        );
        true
    }

    fn sync_brackets(&self, stacked: bool) {
        if self.left_bracket.is_visible() != stacked {
            self.left_bracket.set_visible(stacked);
            self.right_bracket.set_visible(stacked);
        }
    }

    fn clear_stale_manual(&mut self, stack: &[usize]) {
        let Some(manual) = self.manual else {
            return;
        };
        if !stack.contains(&manual) {
            self.manual = None;
            return;
        }
        let Some(auto) = stack.first().copied() else {
            self.manual = None;
            return;
        };
        if auto == manual {
            return;
        }

        let auto_priority = self.views[auto].feature.borrow().priority();
        let auto_seq = self.views[auto].state.request_seq();
        let manual_priority = self.views[manual].feature.borrow().priority();
        if auto_priority > manual_priority && auto_seq > self.manual_seq {
            self.manual = None;
        }
    }
}

impl Default for IslandEngine {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) struct Shell {
    pub(crate) root: gtk4::Box,
    pub(crate) capsule: gtk4::Box,
    pub(crate) content: gtk4::Box,
    pub(crate) left_bracket: gtk4::Label,
    pub(crate) right_bracket: gtk4::Label,
    pub(crate) hovered: Cell<bool>,
}

fn build_shell() -> Shell {
    let root = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .valign(gtk4::Align::Center)
        .halign(gtk4::Align::Center)
        .margin_start(12)
        .margin_end(12)
        .css_classes(["island-wrapper"])
        .build();
    let left_bracket = gtk4::Label::builder()
        .label("(")
        .css_classes(["island-bracket", "left"])
        .visible(false)
        .build();
    let capsule = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .valign(gtk4::Align::Center)
        .halign(gtk4::Align::Center)
        .css_classes(["panel-notch"])
        .visible(false)
        .build();
    if let Some(cursor) = gtk4::gdk::Cursor::from_name("pointer", None) {
        capsule.set_cursor(Some(&cursor));
    }
    let content = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .valign(gtk4::Align::Center)
        .halign(gtk4::Align::Fill)
        .hexpand(true)
        .css_classes(["notch-content"])
        .build();
    capsule.append(&content);
    let right_bracket = gtk4::Label::builder()
        .label(")")
        .css_classes(["island-bracket", "right"])
        .visible(false)
        .build();
    root.append(&left_bracket);
    root.append(&capsule);
    root.append(&right_bracket);

    let hovered = Cell::new(false);
    let enter = gtk4::EventControllerMotion::new();
    let hover_enter = hovered.clone();
    enter.connect_enter(move |_, _, _| hover_enter.set(true));
    let leave = gtk4::EventControllerMotion::new();
    let hover_leave = hovered.clone();
    leave.connect_leave(move |_| hover_leave.set(false));
    capsule.add_controller(enter);
    capsule.add_controller(leave);

    Shell {
        root,
        capsule,
        content,
        left_bracket,
        right_bracket,
        hovered,
    }
}
