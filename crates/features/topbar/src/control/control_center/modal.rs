use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;

use crate::control::{build_panel_window, PanelWindowContext};

use super::modules::backlight;
use super::modules::header::create_header_row;
use super::modules::storage;
use super::modules::toggle_grid::create_cc_grid;
use super::modules::volume;

pub type WindowSlot = Rc<RefCell<Option<gtk4::ApplicationWindow>>>;

thread_local! {
    static ACTIVE_CC_SYNC: RefCell<Option<ActiveCcSync>> = const { RefCell::new(None) };
    static OPEN_PANELS: RefCell<Vec<gtk4::ApplicationWindow>> = const { RefCell::new(Vec::new()) };
}

pub fn close_all_panels() {
    let windows = OPEN_PANELS.with(|panels| std::mem::take(&mut *panels.borrow_mut()));
    for window in windows {
        window.close();
    }
}

pub fn register_panel(window: &gtk4::ApplicationWindow) {
    close_all_panels();
    OPEN_PANELS.with(|panels| panels.borrow_mut().push(window.clone()));
}

pub fn unregister_panel(window: &gtk4::ApplicationWindow) {
    OPEN_PANELS.with(|panels| panels.borrow_mut().retain(|w| w != window));
}

struct ActiveCcSync {
    update_volume: Rc<dyn Fn(f64, bool)>,
    update_brightness: Rc<dyn Fn(f64)>,
}

pub fn sync_cc_volume(vol: f64, muted: bool) {
    ACTIVE_CC_SYNC.with(|s| {
        if let Some(ref sync) = *s.borrow() {
            (sync.update_volume)(vol, muted);
        }
    });
}

pub fn sync_cc_brightness(val: f64) {
    ACTIVE_CC_SYNC.with(|s| {
        if let Some(ref sync) = *s.borrow() {
            (sync.update_brightness)(val);
        }
    });
}

fn register_cc_sync(update_vol: Rc<dyn Fn(f64, bool)>, update_bright: Rc<dyn Fn(f64)>) {
    ACTIVE_CC_SYNC.with(|s| {
        *s.borrow_mut() = Some(ActiveCcSync {
            update_volume: update_vol,
            update_brightness: update_bright,
        });
    });
}

fn clear_cc_sync() {
    ACTIVE_CC_SYNC.with(|s| {
        *s.borrow_mut() = None;
    });
}

/// Closes the panel on clicks outside its content box or on Escape.
pub fn setup_click_outside_dismiss(win: &gtk4::ApplicationWindow, target: &gtk4::Box) {
    let click = gtk4::GestureClick::new();
    let win_c = win.clone();
    let target_c = target.clone();
    click.connect_pressed(move |_, _, x, y| {
        let (bx, by) = target_c
            .translate_coordinates(&win_c, 0.0, 0.0)
            .unwrap_or((0.0, 0.0));
        let w = target_c.width() as f64;
        let h = target_c.height() as f64;
        if x < bx || x > bx + w || y < by || y > by + h {
            win_c.close();
        }
    });
    win.add_controller(click);

    let escape = gtk4::EventControllerKey::new();
    let win_esc = win.clone();
    escape.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape {
            win_esc.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    win.add_controller(escape);
}

fn build_control_center(
    app: &gtk4::Application,
) -> (gtk4::ApplicationWindow, gtk4::Box, gtk4::Box) {
    build_panel_window(
        app,
        PanelWindowContext {
            title: "BabyDraDE Control Center",
            namespace: "babydra-control-center",
            window_css_class: "control-center-window",
            blur_css_class: "control-center-blur-host",
            box_css_class: "control-center-box",
            spacing: 14,
            width: 360,
            height: 480,
        },
    )
}

fn rebuild_cc_contents(
    main_box: &gtk4::Box,
    on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
    vol_icon: gtk4::Image,
) {
    while let Some(child) = main_box.first_child() {
        main_box.remove(&child);
    }

    main_box.append(&create_header_row());

    main_box.append(&create_cc_grid(on_popover_toggled.clone()));

    let (volume_row, vol_sync) = volume::create_volume_row(on_popover_toggled, vol_icon);
    main_box.append(&volume_row);

    let (brightness_row, bright_sync) = backlight::create_brightness();
    main_box.append(&brightness_row);

    register_cc_sync(vol_sync, bright_sync);

    main_box.append(&storage::create_disk_list_box());
}

/// Builds, populates and presents the control-center panel and registers it as open.
pub fn create_cc_window(
    app: &gtk4::Application,
    control_center_window: WindowSlot,
    vol_icon: gtk4::Image,
) -> gtk4::ApplicationWindow {
    let (q_win, blur_host, main_box) = build_control_center(app);

    let popover_active = Rc::new(std::cell::Cell::new(false));
    let popover_active_clone = popover_active.clone();
    let q_win_weak = q_win.downgrade();

    let motion_controller = gtk4::EventControllerMotion::new();
    main_box.add_controller(motion_controller.clone());
    let motion_c = motion_controller;

    let on_popover_toggled = Rc::new(move |is_open: bool| {
        popover_active_clone.set(is_open);
        if !is_open && !motion_c.contains_pointer() {
            if let Some(win) = q_win_weak.upgrade() {
                win.close();
            }
        }
    }) as Rc<dyn Fn(bool)>;

    let on_popover_toggled_opt = Some(on_popover_toggled.clone());
    rebuild_cc_contents(&main_box, on_popover_toggled_opt, vol_icon);

    setup_click_outside_dismiss(&q_win, &blur_host);

    let popover_active_notify = popover_active;
    q_win.connect_is_active_notify(move |win| {
        if !win.is_active() && !popover_active_notify.get() {
            win.close();
        }
    });

    let ccw_inner = control_center_window;
    let q_win_weak_close = q_win.downgrade();
    q_win.connect_close_request(move |_| {
        clear_cc_sync();
        if let Some(win) = q_win_weak_close.upgrade() {
            unregister_panel(&win);
        }
        if let Ok(mut borrow) = ccw_inner.try_borrow_mut() {
            *borrow = None;
        }
        glib::Propagation::Proceed
    });

    q_win.connect_destroy(|_| {
        clear_cc_sync();
    });

    register_panel(&q_win);
    q_win.present();
    q_win
}
