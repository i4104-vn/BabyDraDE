//! Panel tray: a compact capsule that grows downward in place on hover.
//!
//! The first row always ends with the temperature widget. When more than three
//! icons are registered, hovering the capsule reveals the remaining icons in
//! rows of three below it; otherwise the capsule keeps its fixed height. There
//! is no popover and no second bordered surface inside the tray. The extra
//! rows stay open while the pointer is on the capsule or a context menu is
//! open, and fold back after a short grace period once focus has left.

mod menu;
mod render;
mod temperature;

use gtk4::glib;
use gtk4::prelude::*;
use render::TrayVisibility;
use services::tray::{activate_item, get_tray_items, TrayItem};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

thread_local! {
    static LAST_ACTIVE_WINDOW: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// Duration of the downward reveal of the extra icon rows.
const REVEAL_DURATION_MS: u32 = 220;

/// Clicking another application window cannot leave a context menu open.
fn active_window_changed() -> bool {
    let current = services::system::get_active_window().map(|info| (info.app_id, info.title));
    LAST_ACTIVE_WINDOW.with(|last| {
        let mut last = last.borrow_mut();
        let changed = last.as_ref() != current.as_ref();
        *last = current;
        changed
    })
}

pub fn create_tray_widget(window: &gtk4::ApplicationWindow) -> gtk4::Box {
    // The capsule itself is the surface that grows; the temperature item is
    // always present, so the tray is always visible.
    let tray_container = render::build_tray_container();
    tray_container.set_visible(true);

    let temperature = temperature::create_temperature_widget();
    let compact_grid = render::build_tray_grid();
    let overflow_grid = render::build_tray_grid();

    // `SlideDown` grows the extra rows out of the panel edge. Both grids are
    // children of the same capsule, so reveal introduces no inner border.
    let revealer = gtk4::Revealer::new();
    revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    revealer.set_transition_duration(REVEAL_DURATION_MS);
    revealer.set_halign(gtk4::Align::End);
    revealer.set_valign(gtk4::Align::Start);
    revealer.set_child(Some(&overflow_grid));

    tray_container.append(&compact_grid);
    tray_container.append(&revealer);

    let state = Rc::new(RefCell::new(TrayVisibility::default()));
    // `None` forces the first refresh to build the grid even when no SNI items
    // are registered yet (the temperature widget is still present).
    let last_snapshot: Rc<RefCell<Option<Vec<TrayItem>>>> = Rc::new(RefCell::new(None));
    let icon_count = Rc::new(RefCell::new(0usize));

    // One controller on the capsule covers both the compact row and the
    // revealed rows: crossing between them is not a leave.
    let tray_motion = gtk4::EventControllerMotion::new();
    let tray_state = state.clone();
    tray_motion.connect_enter(move |_, _, _| {
        let mut state = tray_state.borrow_mut();
        state.pointer_in_tray = true;
        state.left_at = None;
    });
    let tray_state = state.clone();
    tray_motion.connect_leave(move |_| {
        let mut state = tray_state.borrow_mut();
        state.pointer_in_tray = false;
        state.left_at = Some(Instant::now());
    });
    tray_container.add_controller(tray_motion);

    let window_for_refresh = window.clone();
    let snapshot_for_refresh = last_snapshot.clone();
    let compact_for_refresh = compact_grid.clone();
    let overflow_for_refresh = overflow_grid.clone();
    let temperature_for_refresh = temperature.clone();
    let count_for_refresh = icon_count.clone();

    glib::timeout_add_local(Duration::from_millis(500), move || {
        // Clicking another application window changes the compositor's active
        // window; a menu cannot stay open over a different app.
        if active_window_changed() {
            ui_kit::overlay::context_menu::dismiss_all();
        }

        let current_items = get_tray_items();
        let needs_rebuild = snapshot_for_refresh.borrow().as_ref() != Some(&current_items);

        if needs_rebuild {
            // Compact first row: icons first, temperature pinned at the right.
            while let Some(child) = compact_for_refresh.first_child() {
                compact_for_refresh.remove(&child);
            }
            for (col, item) in render::collapsed_tray_items(&current_items)
                .iter()
                .enumerate()
            {
                let btn = render::build_tray_button(item);
                attach_tray_click_gesture(&btn, item, &window_for_refresh);
                compact_for_refresh.attach(&btn, col as i32, 0, 1, 1);
            }
            compact_for_refresh.attach(
                &temperature_for_refresh,
                render::TRAY_ICONS_PER_ROW as i32,
                0,
                1,
                1,
            );

            // Extra rows below the first one. The placeholder keeps the fourth
            // column allocated so both grids stay the same width.
            while let Some(child) = overflow_for_refresh.first_child() {
                overflow_for_refresh.remove(&child);
            }
            let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
            overflow_for_refresh.attach(&spacer, render::TRAY_ICONS_PER_ROW as i32, 0, 1, 1);
            for (row, chunk) in
                render::chunk_tray_items(render::overflow_tray_items(&current_items))
                    .into_iter()
                    .enumerate()
            {
                for (col, item) in chunk.iter().enumerate() {
                    let btn = render::build_tray_button(item);
                    attach_tray_click_gesture(&btn, item, &window_for_refresh);
                    overflow_for_refresh.attach(&btn, col as i32, row as i32, 1, 1);
                }
            }

            *count_for_refresh.borrow_mut() = current_items.len();
            *snapshot_for_refresh.borrow_mut() = Some(current_items);
        }

        glib::ControlFlow::Continue
    });

    // Polled more often than the item refresh so menu dismissal and the close
    // grace period are both observed promptly.
    let state_for_toggle = state.clone();
    let revealer_for_toggle = revealer.clone();
    let count_for_toggle = icon_count.clone();
    let was_menu_open = Rc::new(RefCell::new(false));

    glib::timeout_add_local(Duration::from_millis(100), move || {
        let menu_open = ui_kit::overlay::context_menu::any_open();
        let mut state = state_for_toggle.borrow_mut();

        if menu_open != *was_menu_open.borrow() {
            // A menu that was keeping us open just closed: restart the grace
            // period so focus returning to the tray does not cause a flicker.
            if *was_menu_open.borrow() && !menu_open && !state.pointer_in_tray {
                state.left_at = Some(Instant::now());
            }
            *was_menu_open.borrow_mut() = menu_open;
        }
        state.menu_open = menu_open;

        let expand = render::should_expand(*count_for_toggle.borrow(), &state, Instant::now());
        drop(state);

        if expand != revealer_for_toggle.reveals_child() {
            revealer_for_toggle.set_reveal_child(expand);
        }

        glib::ControlFlow::Continue
    });

    tray_container
}

fn attach_tray_click_gesture(
    btn: &gtk4::Button,
    item: &TrayItem,
    window: &gtk4::ApplicationWindow,
) {
    let item = item.clone();
    let btn_c = btn.clone();
    let win_c = window.clone();

    let gesture = gtk4::GestureClick::new();
    gesture.set_button(0);

    gesture.connect_pressed(move |g, _, click_x, click_y| {
        let button_num = g.current_button();
        if button_num == 0 {
            return;
        }

        let (window_x, window_y) = btn_c
            .translate_coordinates(&win_c, click_x, click_y)
            .unwrap_or((click_x, click_y));
        let x = window_x as i32 + crate::PANEL_MARGIN_X;
        let y = window_y as i32 + crate::PANEL_MARGIN_Y;

        if !item.menu_path.is_empty() && button_num != 2 {
            menu::show_menu(&item, &btn_c, x, y, button_num);
        } else {
            activate_item(&item, x, y, button_num);
        }
    });

    btn.add_controller(gesture);
}
