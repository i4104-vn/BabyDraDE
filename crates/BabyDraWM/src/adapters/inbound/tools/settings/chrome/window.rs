use super::{pages, sidebar};
use crate::application::ports::SystemPorts;
use animation::gtk::{play_source, PlayOptions};
use animation::PanelMotion;
use common::constants::visual::window::{SETTINGS_PANEL_MARGIN, SETTINGS_PANEL_WIDTH};
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

struct PanelAnimation {
    presence: PanelMotion,
    active: bool,
    closing: bool,
    generation: u64,
}

pub(crate) fn open(ports: SystemPorts) {
    let app = gtk4::Application::builder()
        .application_id("org.babydra.settings")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        ui_kit::init_theme();
        build_window(app, &ports);
    });
    let _ = app.run_with_args::<&str>(&[]);
}

fn build_window(app: &gtk4::Application, ports: &SystemPorts) {
    let window = gtk4::ApplicationWindow::new(app);
    window.set_decorated(false);
    window.add_css_class("panel-window");

    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_namespace(Some("babydra-settings"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
        window.set_margin(edge, 0);
    }
    window.set_exclusive_zone(0);
    window.set_keyboard_mode(KeyboardMode::OnDemand);

    let panel = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    panel.add_css_class("settings-window");
    panel.add_css_class("settings-panel-surface");
    panel.set_width_request(SETTINGS_PANEL_WIDTH);
    panel.set_halign(gtk4::Align::End);
    panel.set_vexpand(true);
    panel.set_margin_top(6);
    panel.set_margin_bottom(SETTINGS_PANEL_MARGIN);
    panel.set_margin_end(SETTINGS_PANEL_MARGIN);
    panel.set_opacity(0.0);

    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);

    let stack = pages::build_stack(ports);
    content.append(&stack);

    let on_select: Rc<dyn Fn(&str)> = {
        let stack = stack.clone();
        Rc::new(move |tab_id| {
            stack.set_visible_child_name(tab_id);
        })
    };

    panel.append(&sidebar::build_sidebar(sidebar::DEFAULT_TAB, on_select));
    panel.append(&content);

    let exit_offset = f64::from(SETTINGS_PANEL_WIDTH + SETTINGS_PANEL_MARGIN);
    let presence = PanelMotion::opening_from_at(exit_offset, Instant::now());
    let anim = Rc::new(RefCell::new(PanelAnimation {
        presence,
        active: true,
        closing: false,
        generation: 0,
    }));

    let start_tick = {
        let panel = panel.clone();
        let anim = Rc::clone(&anim);
        let app = app.clone();
        move || {
            let (presence, generation) = {
                let mut state = anim.borrow_mut();
                state.generation = state.generation.wrapping_add(1);
                state.active = true;
                (state.presence, state.generation)
            };
            let anim_for_complete = Rc::clone(&anim);
            let anim_for_cancel = Rc::clone(&anim);
            let app = app.clone();
            play_source(
                panel.upcast_ref::<gtk4::Widget>(),
                presence,
                PlayOptions::new()
                    .on_complete(move || {
                        let mut state = anim_for_complete.borrow_mut();
                        if state.generation != generation {
                            return;
                        }
                        state.active = false;
                        let should_quit = state.closing;
                        drop(state);
                        if should_quit {
                            app.quit();
                        }
                    })
                    .cancel(move || {
                        let state = anim_for_cancel.borrow();
                        !state.active || state.generation != generation
                    }),
            );
        }
    };

    let trigger_close: Rc<dyn Fn()> = {
        let anim = Rc::clone(&anim);
        let start_tick = start_tick.clone();
        Rc::new(move || {
            let mut state = anim.borrow_mut();
            if state.closing {
                return;
            }
            state.presence.close_to_at(exit_offset, Instant::now());
            state.closing = true;
            state.active = true;
            drop(state);
            start_tick();
        })
    };

    let click_outside = gtk4::GestureClick::new();
    let win_c = window.clone();
    let panel_c = panel.clone();
    let close_on_click = Rc::clone(&trigger_close);
    click_outside.connect_pressed(move |_, _, x, y| {
        let (bx, by) = panel_c
            .translate_coordinates(&win_c, 0.0, 0.0)
            .unwrap_or((0.0, 0.0));
        let w = f64::from(panel_c.width());
        let h = f64::from(panel_c.height());
        if x < bx || x > bx + w || y < by || y > by + h {
            close_on_click();
        }
    });
    window.add_controller(click_outside);

    let key_controller = gtk4::EventControllerKey::new();
    let close_on_esc = Rc::clone(&trigger_close);
    key_controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape {
            close_on_esc();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(key_controller);

    let was_active = Rc::new(Cell::new(false));
    let close_on_unfocus = Rc::clone(&trigger_close);
    window.connect_is_active_notify(move |win| {
        if win.is_active() {
            was_active.set(true);
        } else if was_active.get() {
            close_on_unfocus();
        }
    });

    let close_on_req = Rc::clone(&trigger_close);
    window.connect_close_request(move |_| {
        close_on_req();
        glib::Propagation::Stop
    });

    window.set_child(Some(&panel));
    window.present();
    start_tick();
}
