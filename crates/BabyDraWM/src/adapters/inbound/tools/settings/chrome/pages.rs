use super::sidebar;
use crate::adapters::inbound::tools::settings::models::SystemInfo;
use crate::adapters::inbound::tools::settings::sections;
use crate::application::ports::SystemPorts;
use common::constants::tools::SETTINGS_PLACEHOLDERS as PLACEHOLDERS;
use gtk4::prelude::*;

pub(super) fn build_stack(ports: &SystemPorts) -> gtk4::Stack {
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

    let wifi_page = wrap_scroll_page(&[sections::build_wifi(ports.wifi.clone())]);
    stack.add_named(&wifi_page, Some("wifi"));

    let vpn_page = wrap_scroll_page(&[sections::build_vpn(ports.vpn.clone())]);
    stack.add_named(&vpn_page, Some("vpn"));

    let bluetooth_page = wrap_scroll_page(&[sections::build_bluetooth(ports.bluetooth.clone())]);
    stack.add_named(&bluetooth_page, Some("bluetooth"));

    let certificates_page =
        wrap_scroll_page(&[sections::build_certificates(ports.certificates.clone())]);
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

    let display_page = wrap_scroll_page(&[sections::build_display(ports.display.clone())]);
    stack.add_named(&display_page, Some("display"));

    let general_page =
        wrap_scroll_page(&[sections::build_clipboard(), sections::build_sound_effects()]);
    stack.add_named(&general_page, Some("general"));

    let apps_page = wrap_scroll_page(&[sections::build_apps()]);
    stack.add_named(&apps_page, Some("apps"));

    for &(id, icon, title, subtitle) in PLACEHOLDERS {
        let page = wrap_scroll_page(&[super::placeholder::build_placeholder_page(
            icon, title, subtitle,
        )]);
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
