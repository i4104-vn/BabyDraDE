use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::glib;
use gtk4::prelude::*;
use services::tray::{get_tray_items, TrayItem};

use render::TrayVisibility;

mod extension;
mod menu;
mod render;
mod temperature;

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

/// Builds the tray, its visibility state and the handlers that refresh or expand it.
pub fn create_tray_widget(window: &gtk4::ApplicationWindow) -> gtk4::Box {
    let tray_container = render::build_tray_container();
    tray_container.set_visible(true);

    let collapsed_temperature = temperature::create_temperature_widget();
    let compact_box = render::build_compact_box();
    tray_container.append(&compact_box);

    let state = Rc::new(RefCell::new(TrayVisibility::default()));
    let app = window
        .application()
        .expect("Window must have an application");
    let extension = extension::TrayExtension::new(&app, state.clone());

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
    let extension_for_refresh = extension.clone();
    let collapsed_temp_for_refresh = collapsed_temperature.clone();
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
                menu::attach_tray_click_gesture(&btn, item, &window_for_refresh);
                compact_for_refresh.append(&btn);
            }
            compact_for_refresh.append(&collapsed_temp_for_refresh);

            // The popover owns its rows so the first row can appear instantly and
            // only the overflow rows animate in.
            extension_for_refresh.rebuild(&current_items, &window_for_refresh);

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

    glib::timeout_add_local(Duration::from_millis(40), move || {
        let mut state = state_for_toggle.borrow_mut();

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
