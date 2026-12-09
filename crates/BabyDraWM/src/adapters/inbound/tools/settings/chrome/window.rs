use super::sidebar;
use crate::adapters::inbound::tools::settings::models::SystemInfo;
use crate::adapters::inbound::tools::settings::sections;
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

pub(crate) fn open() {
    let app = gtk4::Application::builder()
        .application_id("org.babydra.settings")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(|app| {
        ui_kit::init_theme();
        build_window(app);
    });
    let _ = app.run_with_args::<&str>(&[]);
}

fn build_window(app: &gtk4::Application) {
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

    let stack = build_stack();
    content.append(&stack);

    let on_select: Rc<dyn Fn(&str)> = {
        let stack = stack.clone();
        Rc::new(move |tab_id| {
            stack.set_visible_child_name(tab_id);
        })
    };

    panel.append(&sidebar::build_sidebar(sidebar::DEFAULT_TAB, on_select));
    panel.append(&content);

    let exit_offset = (SETTINGS_PANEL_WIDTH + SETTINGS_PANEL_MARGIN) as f64;
    let presence = crate::domain::motion::settings_panel(Instant::now(), exit_offset);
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
        let w = panel_c.width() as f64;
        let h = panel_c.height() as f64;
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

fn build_stack() -> gtk4::Stack {
    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(160);
    stack.set_vhomogeneous(false);
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    let info = SystemInfo::read();

    let about_page = wrap_scroll_page(&[
        sections::build_about(&info),
        sections::build_hardware(&info),
    ]);
    stack.add_named(&about_page, Some("about"));

    let wifi_page = wrap_scroll_page(&[sections::build_wifi()]);
    stack.add_named(&wifi_page, Some("wifi"));

    let vpn_page = wrap_scroll_page(&[sections::build_vpn()]);
    stack.add_named(&vpn_page, Some("vpn"));

    let bluetooth_page = wrap_scroll_page(&[sections::build_bluetooth()]);
    stack.add_named(&bluetooth_page, Some("bluetooth"));

    let certificates_page = wrap_scroll_page(&[sections::build_certificates()]);
    stack.add_named(&certificates_page, Some("certificates"));

    let hosts_page = wrap_scroll_page(&[sections::build_hosts()]);
    stack.add_named(&hosts_page, Some("hosts"));

    let power_page = wrap_scroll_page(&[sections::build_power()]);
    stack.add_named(&power_page, Some("power"));

    let startup_page = wrap_scroll_page(&[sections::build_startup()]);
    stack.add_named(&startup_page, Some("startup"));

    let env_page = wrap_scroll_page(&[sections::build_env()]);
    stack.add_named(&env_page, Some("env"));

    let appearance_page = wrap_scroll_page(&[sections::build_appearance()]);
    stack.add_named(&appearance_page, Some("appearance"));

    let display_page = wrap_scroll_page(&[sections::build_display()]);
    stack.add_named(&display_page, Some("display"));

    let general_page =
        wrap_scroll_page(&[sections::build_clipboard(), sections::build_sound_effects()]);
    stack.add_named(&general_page, Some("general"));

    let apps_page = wrap_scroll_page(&[sections::build_apps()]);
    stack.add_named(&apps_page, Some("apps"));

    const PLACEHOLDERS: &[(&str, &str, &str, &str)] = &[(
        "keybinds",
        "settings",
        "Keybinds",
        "Keyboard shortcuts and compositor bindings will appear here.",
    )];

    for &(id, icon, title, subtitle) in PLACEHOLDERS {
        let page = wrap_scroll_page(&[build_placeholder_page(icon, title, subtitle)]);
        stack.add_named(&page, Some(id));
    }

    stack.set_visible_child_name(sidebar::DEFAULT_TAB);
    stack
}

fn wrap_scroll_page(children: &[gtk4::Widget]) -> gtk4::ScrolledWindow {
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);

    let view = gtk4::Box::new(gtk4::Orientation::Vertical, 24);
    view.add_css_class("settings-content");
    for child in children {
        view.append(child);
    }
    scroll.set_child(Some(&view));
    scroll
}

fn build_placeholder_page(icon: &str, title: &str, subtitle: &str) -> gtk4::Widget {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 14);

    let heading = gtk4::Label::new(Some(title));
    heading.add_css_class("settings-page-title");
    heading.set_xalign(0.0);
    section.append(&heading);

    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    card.add_css_class("settings-placeholder-card");
    card.set_valign(gtk4::Align::Start);

    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    row.set_valign(gtk4::Align::Center);
    row.append(&ui_kit::get_icon(icon, 24));

    let text_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    let title_label = gtk4::Label::new(Some(title));
    title_label.add_css_class("settings-about-name");
    title_label.set_xalign(0.0);
    text_box.append(&title_label);

    let subtitle_label = gtk4::Label::new(Some(subtitle));
    subtitle_label.add_css_class("settings-about-meta");
    subtitle_label.set_xalign(0.0);
    subtitle_label.set_wrap(true);
    text_box.append(&subtitle_label);

    row.append(&text_box);
    card.append(&row);
    section.append(&card);

    section.upcast()
}
