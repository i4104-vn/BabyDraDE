use common::constants::topbar::{
    ICON_REVEAL_ANIMATION_MS, ICON_REVEAL_BASE_DELAY_MS, ICON_REVEAL_CLASS, ICON_REVEAL_STAGGER_MS,
};
use gtk4::prelude::*;
use std::time::Duration;

fn build_skeleton_pill(width: i32) -> gtk4::Box {
    let pill = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    pill.add_css_class("topbar-skeleton");
    pill.set_size_request(width, 28);
    pill.set_valign(gtk4::Align::Center);
    pill
}

pub(super) fn build_left_skeleton() -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    cluster.set_valign(gtk4::Align::Center);
    cluster.append(&build_skeleton_pill(34));
    cluster.append(&build_skeleton_pill(88));
    cluster
}

pub(super) fn build_center_skeleton() -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    cluster.set_valign(gtk4::Align::Center);
    cluster.set_halign(gtk4::Align::Center);
    cluster.set_size_request(180, 28);

    let pill = build_skeleton_pill(180);
    pill.set_halign(gtk4::Align::Center);
    cluster.append(&pill);
    cluster
}

pub(super) fn build_right_skeleton(clock: &gtk4::Button) -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    cluster.set_valign(gtk4::Align::Center);
    cluster.set_halign(gtk4::Align::End);
    cluster.set_size_request(228, 28);

    let tray = build_skeleton_pill(64);
    tray.add_css_class("panel-tray-box");

    let status = build_skeleton_pill(152);
    status.add_css_class("status-indicators-box");

    let spinner = gtk4::Spinner::new();
    spinner.add_css_class("status-icon");
    spinner.set_size_request(16, 16);
    spinner.set_hexpand(true);
    spinner.set_halign(gtk4::Align::Center);
    spinner.set_valign(gtk4::Align::Center);
    spinner.start();
    status.append(&spinner);
    status.append(clock);

    cluster.append(&tray);
    cluster.append(&status);
    cluster
}

pub(super) fn make_slot_stack(skeleton: &impl IsA<gtk4::Widget>) -> gtk4::Stack {
    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(80);
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    stack.add_named(skeleton, Some("skeleton"));
    stack.set_visible_child_name("skeleton");
    stack
}

fn is_reveal_icon(widget: &gtk4::Widget) -> bool {
    widget
        .css_classes()
        .iter()
        .any(|class| matches!(class.as_str(), "status-icon" | "panel-tray-item-btn"))
}

fn collect_reveal_icons(widget: &gtk4::Widget, icons: &mut Vec<gtk4::Widget>) {
    if is_reveal_icon(widget) {
        if widget.is_visible() {
            icons.push(widget.clone());
        }
        return;
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        collect_reveal_icons(&current, icons);
        child = current.next_sibling();
    }
}

pub(crate) fn trigger_icon_pop(icon: &gtk4::Widget) {
    icon.remove_css_class(ICON_REVEAL_CLASS);
    icon.set_opacity(1.0);
    icon.add_css_class(ICON_REVEAL_CLASS);
    let cleanup_icon = icon.clone();
    gtk4::glib::timeout_add_local_once(
        Duration::from_millis(ICON_REVEAL_ANIMATION_MS + 20),
        move || cleanup_icon.remove_css_class(ICON_REVEAL_CLASS),
    );
}

pub(super) fn reveal_icons_left_to_right(container: &gtk4::Widget) {
    let mut icons = Vec::new();
    collect_reveal_icons(container, &mut icons);
    for (index, icon) in icons.into_iter().enumerate() {
        icon.set_opacity(0.0);
        let delay = Duration::from_millis(
            ICON_REVEAL_BASE_DELAY_MS + index as u64 * ICON_REVEAL_STAGGER_MS,
        );
        gtk4::glib::timeout_add_local_once(delay, move || trigger_icon_pop(&icon));
    }
}
