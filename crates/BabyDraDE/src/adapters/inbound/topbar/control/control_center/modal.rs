use self::panel::build_control_center;
pub use self::panel::setup_click_outside_dismiss;
use super::modules::backlight;
use super::modules::storage;
use super::modules::volume;
use super::sections::header::create_header_row;
use super::sections::toggle_grid::create_cc_grid;
use crate::adapters::inbound::topbar::overlay::dismiss_all;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

#[path = "panel.rs"]
mod panel;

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
    dismiss_all();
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

fn rebuild_cc_contents(
    main_box: &gtk4::Box,
    on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
    vol_icon: gtk4::Image,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    while let Some(child) = main_box.first_child() {
        main_box.remove(&child);
    }

    main_box.append(&create_header_row(commands.clone()));

    main_box.append(&create_cc_grid(
        on_popover_toggled.clone(),
        reader.clone(),
        commands.clone(),
    ));

    let (volume_row, vol_sync) = volume::create_volume_row(
        on_popover_toggled,
        vol_icon,
        reader.clone(),
        commands.clone(),
    );
    main_box.append(&ui_kit::components::wrap_with_spotlight(&volume_row, 16.0));

    let (brightness_row, bright_sync) = backlight::create_brightness(reader.clone(), commands);
    main_box.append(&ui_kit::components::wrap_with_spotlight(
        &brightness_row,
        16.0,
    ));

    register_cc_sync(vol_sync, bright_sync);

    main_box.append(&storage::create_disk_list_box(reader));
}

pub fn create_cc_window(
    app: &gtk4::Application,
    control_center_window: WindowSlot,
    vol_icon: gtk4::Image,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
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
    rebuild_cc_contents(
        &main_box,
        on_popover_toggled_opt,
        vol_icon,
        reader,
        commands,
    );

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
