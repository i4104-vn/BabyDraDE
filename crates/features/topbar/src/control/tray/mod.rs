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

    let last_snapshot: Rc<RefCell<Option<Vec<TrayItem>>>> = Rc::new(RefCell::new(None));
    let icon_count = Rc::new(Cell::new(0usize));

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
        if active_window_changed() {
            ui_kit::overlay::context_menu::dismiss_all();
        }

        let current_items = get_tray_items();
        let needs_rebuild = snapshot_for_refresh.borrow().as_ref() != Some(&current_items);

        if needs_rebuild {
            while let Some(child) = compact_for_refresh.first_child() {
                compact_for_refresh.remove(&child);
            }
            for item in render::compact_tray_items(&current_items) {
                let btn = render::build_tray_button(item);
                attach_tray_click_gesture(&btn, item, &window_for_refresh);
                compact_for_refresh.append(&btn);
            }
            compact_for_refresh.append(&collapsed_temp_for_refresh);

            while let Some(child) = grid_for_refresh.first_child() {
                grid_for_refresh.remove(&child);
            }

            for (col, item) in render::compact_tray_items(&current_items)
                .iter()
                .enumerate()
            {
                let btn = render::build_tray_button(item);
                attach_tray_click_gesture(&btn, item, &window_for_refresh);
                grid_for_refresh.attach(&btn, col as i32, 0, 1, 1);
            }
            grid_for_refresh.attach(
                &expanded_temp_for_refresh,
                render::COMPACT_ICON_COUNT as i32,
                0,
                1,
                1,
            );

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

    let state_for_toggle = state.clone();
    let count_for_toggle = icon_count.clone();
    let window_for_toggle = window.clone();
    let tray_for_toggle = tray_container.clone();
    let extension_for_toggle = extension.clone();
    let is_expanded = Rc::new(Cell::new(false));
    let was_menu_open = Rc::new(RefCell::new(false));

    glib::timeout_add_local(Duration::from_millis(100), move || {
        let mut state = state_for_toggle.borrow_mut();

        if active_window_changed() {
            ui_kit::overlay::context_menu::dismiss_all();
            state.pointer_in_tray = false;
            state.pointer_in_extension = false;
            state.left_at = None;
        }

        let menu_open = ui_kit::overlay::context_menu::any_open();

        // Clicking another application window changes active window: dismiss menus and close popover immediately.
        if active_window_changed() {
            ui_kit::overlay::context_menu::dismiss_all();
            state.pointer_in_tray = false;
            state.pointer_in_extension = false;
            state.left_at = None;
        }

        let menu_open = ui_kit::overlay::context_menu::any_open();

        if menu_open != *was_menu_open.borrow() {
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
                tray_for_toggle.set_opacity(0.0);
                extension_for_toggle.show(&window_for_toggle, &tray_for_toggle);
            } else {
                tray_for_toggle.set_opacity(1.0);
                extension_for_toggle.hide();
                let mut state = state_for_toggle.borrow_mut();
                state.pointer_in_extension = false;
                state.pointer_in_tray = false;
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
