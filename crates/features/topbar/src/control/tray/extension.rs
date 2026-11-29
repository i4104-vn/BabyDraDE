use gtk4::glib;
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::tray::TrayItem;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use super::menu;
use super::render::{
    build_tray_button, chunk_tray_items, compact_tray_items, TrayVisibility, COMPACT_ICON_COUNT,
};
use super::temperature::create_temperature_widget;

/// Each overflow row slides in on its own, shortly after the first row is shown.
const ROW_REVEAL_DURATION_MS: u32 = 180;
const ROW_START_DELAY_MS: u32 = 30;
const ROW_STAGGER_DELAY_MS: u32 = 55;

#[derive(Clone)]
pub(super) struct TrayExtension {
    window: gtk4::ApplicationWindow,
    content: gtk4::Box,
    first_row: gtk4::Box,
    rows_box: gtk4::Box,
    temperature: gtk4::Button,
    row_revealers: Rc<RefCell<Vec<gtk4::Revealer>>>,
    want_visible: Rc<Cell<bool>>,
    /// Invalidates pending row-reveal timers when the popover is hidden/rebuilt.
    generation: Rc<Cell<u64>>,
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

        // Row 0 is always present and never animated: two tray icons + temperature.
        let first_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        first_row.set_halign(gtk4::Align::Center);

        // Every row below it gets its own revealer so only those rows animate in.
        let rows_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        rows_box.set_halign(gtk4::Align::Center);
        rows_box.set_visible(false);

        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        content.add_css_class("tray-dropdown-card");
        content.set_halign(gtk4::Align::Center);
        content.set_valign(gtk4::Align::Start);
        content.append(&first_row);
        content.append(&rows_box);

        // No top-level Revealer: the card and its first row appear immediately.
        window.set_child(Some(&content));

        let temperature = create_temperature_widget();
        first_row.append(&temperature);

        let motion = gtk4::EventControllerMotion::new();
        let enter_state = state.clone();
        motion.connect_enter(move |_, _, _| {
            let mut s = enter_state.borrow_mut();
            s.pointer_in_extension = true;
            s.pointer_in_tray = false;
            s.left_at = None;
        });
        let leave_state = state.clone();
        motion.connect_leave(move |_| {
            let mut s = leave_state.borrow_mut();
            s.pointer_in_extension = false;
            s.pointer_in_tray = false;
            s.left_at = Some(std::time::Instant::now());
        });
        window.add_controller(motion);

        let focus = gtk4::EventControllerFocus::new();
        let focus_state = state.clone();
        focus.connect_leave(move |_| {
            let mut s = focus_state.borrow_mut();
            s.pointer_in_extension = false;
            s.pointer_in_tray = false;
            s.left_at = Some(std::time::Instant::now());
        });
        window.add_controller(focus);

        Self {
            window,
            content,
            first_row,
            rows_box,
            temperature,
            row_revealers: Rc::new(RefCell::new(Vec::new())),
            want_visible: Rc::new(Cell::new(false)),
            generation: Rc::new(Cell::new(0)),
        }
    }

    /// Rebuilds the popover rows from the latest tray snapshot.
    pub(super) fn rebuild(&self, items: &[TrayItem], panel_window: &gtk4::ApplicationWindow) {
        self.generation.set(self.generation.get().wrapping_add(1));
        if !self.want_visible.get() {
            self.window.set_visible(false);
        }

        while let Some(child) = self.first_row.first_child() {
            self.first_row.remove(&child);
        }
        for item in compact_tray_items(items) {
            let btn = build_tray_button(item);
            menu::attach_tray_click_gesture(&btn, item, panel_window);
            self.first_row.append(&btn);
        }
        self.first_row.append(&self.temperature);

        while let Some(child) = self.rows_box.first_child() {
            self.rows_box.remove(&child);
        }

        let mut revealers = self.row_revealers.borrow_mut();
        revealers.clear();

        if let Some(overflow) = items.get(COMPACT_ICON_COUNT..) {
            for chunk in chunk_tray_items(overflow) {
                let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
                row_box.set_halign(gtk4::Align::Center);
                row_box.set_margin_top(4);
                for item in chunk {
                    let btn = build_tray_button(item);
                    menu::attach_tray_click_gesture(&btn, item, panel_window);
                    row_box.append(&btn);
                }

                let revealer = gtk4::Revealer::new();
                revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
                revealer.set_transition_duration(ROW_REVEAL_DURATION_MS);
                revealer.set_child(Some(&row_box));

                if self.want_visible.get() {
                    revealer.set_transition_duration(0);
                    revealer.set_reveal_child(true);
                    revealer.set_transition_duration(ROW_REVEAL_DURATION_MS);
                }

                self.rows_box.append(&revealer);
                revealers.push(revealer);
            }
        }

        self.rows_box.set_visible(!revealers.is_empty());
    }

    pub(super) fn show(&self, panel: &gtk4::ApplicationWindow, tray: &gtk4::Box) {
        let (tray_x, tray_y) = tray
            .translate_coordinates(panel, 0.0, 0.0)
            .unwrap_or((0.0, 0.0));
        let tray_w = tray.width().max(1);
        let tray_screen_x = crate::PANEL_MARGIN_X + tray_x.round() as i32;
        let tray_screen_y = crate::PANEL_MARGIN_Y + tray_y.round() as i32;
        let tray_screen_right = tray_screen_x + tray_w;

        let (_, nat_w, _, _) = self.first_row.measure(gtk4::Orientation::Horizontal, -1);
        let popover_w = nat_w.max(tray_w);

        let mut left_pos = tray_screen_right - popover_w;
        let min_left = crate::PANEL_MARGIN_X;
        let max_left = (crate::PANEL_MARGIN_X + panel.width() - popover_w).max(min_left);
        left_pos = left_pos.clamp(min_left, max_left);

        self.window.set_width_request(popover_w);
        self.content.set_width_request(popover_w);
        self.window.set_margin(Edge::Left, left_pos);
        self.window.set_margin(Edge::Top, tray_screen_y);

        self.want_visible.set(true);
        // The card and its first row appear with no animation.
        self.window.set_visible(true);
        self.reveal_rows_staggered();
    }

    /// Collapses then reveals the overflow rows one by one, leaving row 0 instant.
    fn reveal_rows_staggered(&self) {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);

        for (idx, revealer) in self.row_revealers.borrow().iter().enumerate() {
            revealer.set_transition_duration(0);
            revealer.set_reveal_child(false);
            revealer.set_transition_duration(ROW_REVEAL_DURATION_MS);

            let revealer = revealer.clone();
            let generation_state = self.generation.clone();
            let want_visible = self.want_visible.clone();
            let delay = ROW_START_DELAY_MS + idx as u32 * ROW_STAGGER_DELAY_MS;
            glib::timeout_add_local_once(Duration::from_millis(delay as u64), move || {
                if generation_state.get() == generation && want_visible.get() {
                    revealer.set_reveal_child(true);
                }
            });
        }
    }

    pub(super) fn hide(&self) {
        self.want_visible.set(false);
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);

        let revealers = self.row_revealers.borrow();
        if revealers.is_empty() {
            self.window.set_visible(false);
            return;
        }

        let count = revealers.len();
        for (idx, revealer) in revealers.iter().enumerate().rev() {
            let step = (count - 1 - idx) as u32;
            let revealer = revealer.clone();
            let generation_state = self.generation.clone();
            let delay = ROW_START_DELAY_MS + step * ROW_STAGGER_DELAY_MS;
            glib::timeout_add_local_once(Duration::from_millis(delay as u64), move || {
                if generation_state.get() == generation {
                    revealer.set_reveal_child(false);
                }
            });
        }

        let hide_at =
            ROW_START_DELAY_MS + (count as u32 - 1) * ROW_STAGGER_DELAY_MS + ROW_REVEAL_DURATION_MS;
        let generation_state = self.generation.clone();
        let window = self.window.clone();
        glib::timeout_add_local_once(Duration::from_millis(hide_at as u64), move || {
            if generation_state.get() == generation {
                window.set_visible(false);
            }
        });
    }
}
