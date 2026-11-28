//! Panel tray: a compact icon row whose extra rows grow out on a separate surface.
//!
//! The compact row shows two SNI icons plus the temperature widget: three
//! visible icons by default. When more are registered, hovering reveals the
//! remaining icons in rows of three on a standalone layer-shell window placed
//! flush against the tray, so the panel window never grows and no other panel
//! widget moves. It stays open while either surface is hovered or a context
//! menu is open, then folds away after a short grace period.

mod extension;
mod menu;
mod render;
mod temperature;

use gtk4::glib;
use gtk4::prelude::*;
use render::TrayVisibility;
use services::tray::{activate_item, get_tray_items, TrayItem};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

thread_local! {
    static LAST_ACTIVE_WINDOW: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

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
    let tray_container = render::build_tray_container();
    // The temperature item is always present, so the tray itself is always visible.
    tray_container.set_visible(true);

    let collapsed_temperature = temperature::create_temperature_widget();
    let expanded_temperature = temperature::create_temperature_widget();
    let compact_box = render::build_compact_box();
    tray_container.append(&compact_box);

    let state = Rc::new(RefCell::new(TrayVisibility::default()));
    let app = window
        .application()
        .expect("Window must have an application");
    let extension = extension::TrayExtension::new(&app, state.clone());
    let expanded_grid = extension.grid().clone();

    // `None` forces the first refresh to build the grid even when no SNI items
    // are registered yet (the temperature widget is still present).
    let last_snapshot: Rc<RefCell<Option<Vec<TrayItem>>>> = Rc::new(RefCell::new(None));
    let icon_count = Rc::new(Cell::new(0usize));

    // The compact row lives in the panel; the extension owns its own controller.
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
    let compact_for_refresh = compact_box.clone();
    let grid_for_refresh = expanded_grid.clone();
    let collapsed_temp_for_refresh = collapsed_temperature.clone();
    let expanded_temp_for_refresh = expanded_temperature.clone();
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
            // Compact row: at most COMPACT_ICON_COUNT icons, followed by temperature on the right.
            while let Some(child) = compact_for_refresh.first_child() {
                compact_for_refresh.remove(&child);
            }
            for item in render::compact_tray_items(&current_items) {
                let btn = render::build_tray_button(item);
                attach_tray_click_gesture(&btn, item, &window_for_refresh);
                compact_for_refresh.append(&btn);
            }
            compact_for_refresh.append(&collapsed_temp_for_refresh);

            // Popover grid: 3 columns per row (3 * n).
            // Row 0 has up to 2 items + temperature in column 2.
            // Remaining items (from index 2 onwards) fill row 1, 2, ... in rows of 3.
            while let Some(child) = grid_for_refresh.first_child() {
                grid_for_refresh.remove(&child);
            }

            // Row 0: first 2 items (columns 0 and 1)
            for (col, item) in render::compact_tray_items(&current_items)
                .iter()
                .enumerate()
            {
                let btn = render::build_tray_button(item);
                attach_tray_click_gesture(&btn, item, &window_for_refresh);
                grid_for_refresh.attach(&btn, col as i32, 0, 1, 1);
            }
            // Row 0, column 2: temperature widget
            grid_for_refresh.attach(
                &expanded_temp_for_refresh,
                render::COMPACT_ICON_COUNT as i32,
                0,
                1,
                1,
            );

            // Remaining items from index 2 onwards: rows 1, 2, ... in chunks of 3
            if current_items.len() > render::COMPACT_ICON_COUNT {
                let overflow_items = &current_items[render::COMPACT_ICON_COUNT..];
                for (row_idx, chunk) in render::chunk_tray_items(overflow_items)
                    .into_iter()
                    .enumerate()
                {
                    let grid_row = (row_idx + 1) as i32;
                    for (col, item) in chunk.iter().enumerate() {
                        let btn = render::build_tray_button(item);
                        attach_tray_click_gesture(&btn, item, &window_for_refresh);
                        grid_for_refresh.attach(&btn, col as i32, grid_row, 1, 1);
                    }
                }
            }

            count_for_refresh.set(current_items.len());
            *snapshot_for_refresh.borrow_mut() = Some(current_items);
        }

        glib::ControlFlow::Continue
    });

    // Polled more often than the item refresh so menu dismissal and the close
    // grace period are both observed promptly.
    let state_for_toggle = state.clone();
    let count_for_toggle = icon_count.clone();
    let window_for_toggle = window.clone();
    let tray_for_toggle = tray_container.clone();
    let extension_for_toggle = extension.clone();
    let is_expanded = Rc::new(Cell::new(false));
    let was_menu_open = Rc::new(RefCell::new(false));

    glib::timeout_add_local(Duration::from_millis(100), move || {
        let menu_open = ui_kit::overlay::context_menu::any_open();
        let mut state = state_for_toggle.borrow_mut();

        if menu_open != *was_menu_open.borrow() {
            // A menu that was keeping us open just closed: restart the grace
            // period so focus returning to the tray does not flicker.
            if *was_menu_open.borrow()
                && !menu_open
                && !state.pointer_in_tray
                && !state.pointer_in_extension
            {
                state.left_at = Some(Instant::now());
            }
            *was_menu_open.borrow_mut() = menu_open;
        }
        state.menu_open = menu_open;

        let expand = render::should_expand(count_for_toggle.get(), &state, Instant::now());
        drop(state);

        if expand != is_expanded.get() {
            is_expanded.set(expand);
            if expand {
                extension_for_toggle.show(&window_for_toggle, &tray_for_toggle);
            } else {
                extension_for_toggle.hide();
                state_for_toggle.borrow_mut().pointer_in_extension = false;
            }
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

        let root_win = btn_c.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
        let (window_x, window_y) = if let Some(ref r) = root_win {
            btn_c
                .translate_coordinates(r, click_x, click_y)
                .unwrap_or((click_x, click_y))
        } else {
            btn_c
                .translate_coordinates(&win_c, click_x, click_y)
                .unwrap_or((click_x, click_y))
        };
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
