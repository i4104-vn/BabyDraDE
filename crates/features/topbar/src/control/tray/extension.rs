//! Standalone surface hosting the tray's extra icon rows.
//!
//! A layer-shell window is used instead of `GtkPopover`: GTK 4's Wayland popup
//! renderer crashes when a popover is positioned over its parent, which is
//! exactly where this tray needs to grow from. The window sits flush below the
//! panel at the tray's x/width, has a zero exclusive zone so the compositor
//! layout is untouched, and shares the capsule's styling so both surfaces read
//! as one expanding tray.

use gtk4::glib;
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::render::{build_expanded_grid, TrayVisibility};

const REVEAL_DURATION_MS: u32 = 220;

#[derive(Clone)]
pub(super) struct TrayExtension {
    window: gtk4::ApplicationWindow,
    content: gtk4::Box,
    grid: gtk4::Grid,
    revealer: gtk4::Revealer,
    want_visible: Rc<Cell<bool>>,
}

impl TrayExtension {
    pub(super) fn new(app: &gtk4::Application, state: Rc<RefCell<TrayVisibility>>) -> Self {
        let window = gtk4::ApplicationWindow::builder()
            .application(app)
            .decorated(false)
            .build();
        window.add_css_class("panel-window");
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_namespace(Some("babydra-tray-extension"));
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, false);
        window.set_anchor(Edge::Bottom, false);
        window.set_exclusive_zone(-1);
        window.set_keyboard_mode(KeyboardMode::None);
        window.set_visible(false);

        let grid = build_expanded_grid();

        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        content.add_css_class("tray-dropdown-card");
        content.set_halign(gtk4::Align::Center);
        content.set_valign(gtk4::Align::Start);
        content.append(&grid);

        let revealer = gtk4::Revealer::new();
        revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
        revealer.set_transition_duration(REVEAL_DURATION_MS);
        revealer.set_child(Some(&content));

        window.set_child(Some(&revealer));

        // The extension is outside the panel's widget tree, so it needs its own
        // hover controller to keep the rows open while the pointer is on them.
        let motion = gtk4::EventControllerMotion::new();
        let enter_state = state.clone();
        motion.connect_enter(move |_, _, _| {
            let mut state = enter_state.borrow_mut();
            state.pointer_in_extension = true;
            state.left_at = None;
        });
        let leave_state = state.clone();
        motion.connect_leave(move |_| {
            let mut state = leave_state.borrow_mut();
            state.pointer_in_extension = false;
            state.left_at = Some(Instant::now());
        });
        window.add_controller(motion);

        Self {
            window,
            content,
            grid,
            revealer,
            want_visible: Rc::new(Cell::new(false)),
        }
    }

    pub(super) fn grid(&self) -> &gtk4::Grid {
        &self.grid
    }

    /// Aligns the surface directly over the tray capsule and reveals the rows.
    pub(super) fn show(&self, panel: &gtk4::ApplicationWindow, tray: &gtk4::Box) {
        let (tray_x, tray_y) = tray
            .translate_coordinates(panel, 0.0, 0.0)
            .unwrap_or((0.0, 0.0));
        let tray_w = tray.width().max(1);
        let tray_screen_x = crate::PANEL_MARGIN_X + tray_x.round() as i32;
        let tray_screen_y = crate::PANEL_MARGIN_Y + tray_y.round() as i32;
        let tray_screen_right = tray_screen_x + tray_w;

        let (_, nat_w, _, _) = self.content.measure(gtk4::Orientation::Horizontal, -1);
        let popover_w = nat_w.max(tray_w);

        // Align the popover with the tray's right edge so it covers the tray and expands left/down
        let mut left_pos = tray_screen_right - popover_w;
        let min_left = crate::PANEL_MARGIN_X;
        let max_left = (crate::PANEL_MARGIN_X + panel.width() - popover_w).max(min_left);
        left_pos = left_pos.clamp(min_left, max_left);

        self.window.set_margin(Edge::Left, left_pos);
        self.window.set_margin(Edge::Top, tray_screen_y);

        self.want_visible.set(true);
        self.window.set_visible(true);
        self.revealer.set_reveal_child(true);
    }

    /// Folds the rows away and unmaps the surface after the slide completes.
    pub(super) fn hide(&self) {
        self.want_visible.set(false);
        self.revealer.set_reveal_child(false);

        let want_visible = self.want_visible.clone();
        let window = self.window.clone();
        glib::timeout_add_local_once(
            Duration::from_millis(REVEAL_DURATION_MS as u64),
            move || {
                if !want_visible.get() {
                    window.set_visible(false);
                }
            },
        );
    }
}
