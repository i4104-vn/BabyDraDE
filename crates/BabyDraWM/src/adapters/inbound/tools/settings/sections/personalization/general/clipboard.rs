use common::constants::tools::{
    CLIPBOARD_CARD_SPACING as CARD_SPACING, CLIPBOARD_ICON_SIZE as ICON_SIZE,
    CLIPBOARD_LABEL_WIDTH as LABEL_WIDTH, CLIPBOARD_SECTION_SPACING as SECTION_SPACING,
    CLIPBOARD_STRETCH_MS as STRETCH_MS, CLIPBOARD_SUB_HEIGHT as SUB_HEIGHT,
    CLIPBOARD_SWITCH_HEIGHT as SWITCH_HEIGHT, CLIPBOARD_SWITCH_WIDTH as SWITCH_WIDTH,
};
use gtk4::prelude::*;
use services::config::{load_clipboard_config, save_clipboard_config};
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use ui_kit::get_icon;

fn apply_state(
    card: &gtk4::Box,
    switch: &gtk4::Button,
    on: bool,
    off_caption: &str,
    on_caption: &str,
) {
    if on {
        card.add_css_class("is-on");
    } else {
        card.remove_css_class("is-on");
    }

    switch.set_tooltip_text(Some(if on { on_caption } else { off_caption }));
}

pub(crate) fn build_clipboard() -> gtk4::Widget {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, SECTION_SPACING);

    let header = gtk4::Label::new(Some(&trans("settings.general_clipboard")));
    header.add_css_class("settings-section-title");
    header.set_xalign(0.0);
    section.append(&header);

    let card = gtk4::Box::new(gtk4::Orientation::Vertical, CARD_SPACING);
    card.add_css_class("u013");
    card.add_css_class("u013-card");

    let animations_enabled =
        gtk4::Settings::default().is_some_and(|settings| settings.is_gtk_enable_animations());
    if !animations_enabled {
        card.add_css_class("no-motion");
    }
    section.append(&card);

    let switch_slot = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    switch_slot.set_halign(gtk4::Align::Center);

    let switch = gtk4::Button::new();
    switch.add_css_class("u013-sw");
    switch.set_size_request(SWITCH_WIDTH, SWITCH_HEIGHT);

    let inner = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    inner.set_hexpand(true);
    inner.set_vexpand(true);

    let layer = gtk4::Overlay::new();
    layer.set_hexpand(true);
    layer.set_vexpand(true);

    let fill = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    fill.add_css_class("u013-fill");
    fill.set_hexpand(true);
    fill.set_vexpand(true);
    fill.set_can_target(false);
    layer.set_child(Some(&fill));

    let knob = gtk4::Overlay::new();
    knob.add_css_class("u013-knob");
    knob.set_halign(gtk4::Align::Start);
    knob.set_valign(gtk4::Align::Start);
    knob.set_can_target(false);

    let close_icon = get_icon("close", ICON_SIZE);
    close_icon.add_css_class("u013-x");
    close_icon.set_halign(gtk4::Align::Center);
    close_icon.set_valign(gtk4::Align::Center);
    close_icon.set_can_target(false);
    knob.set_child(Some(&close_icon));

    let check_icon = get_icon("check", ICON_SIZE);
    check_icon.add_css_class("u013-v");
    check_icon.set_halign(gtk4::Align::Center);
    check_icon.set_valign(gtk4::Align::Center);
    check_icon.set_can_target(false);
    knob.add_overlay(&check_icon);

    layer.add_overlay(&knob);
    inner.append(&layer);
    switch.set_child(Some(&inner));
    switch_slot.append(&switch);
    card.append(&switch_slot);

    let txt = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    txt.add_css_class("u013-txt");
    txt.set_width_request(LABEL_WIDTH);
    txt.set_halign(gtk4::Align::Center);

    let lab = gtk4::Label::new(Some(&trans("settings.general_clipboard_enable")));
    lab.add_css_class("u013-lab");
    lab.set_xalign(0.5);
    txt.append(&lab);

    let off_caption = trans("settings.general_clipboard_enable_desc");
    let on_caption = trans("settings.general_clipboard_desc");

    let sub = gtk4::Overlay::new();
    sub.add_css_class("u013-sub");
    sub.set_height_request(SUB_HEIGHT);
    sub.set_halign(gtk4::Align::Center);

    let off_label = gtk4::Label::new(Some(&off_caption));
    off_label.add_css_class("u013-sub-off");
    off_label.set_xalign(0.5);
    off_label.set_halign(gtk4::Align::Center);
    off_label.set_valign(gtk4::Align::Start);
    off_label.set_height_request(SUB_HEIGHT);
    off_label.set_lines(1);
    off_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    sub.set_child(Some(&off_label));

    let on_label = gtk4::Label::new(Some(&on_caption));
    on_label.add_css_class("u013-sub-on");
    on_label.set_xalign(0.5);
    on_label.set_halign(gtk4::Align::Center);
    on_label.set_valign(gtk4::Align::Start);
    on_label.set_height_request(SUB_HEIGHT);
    on_label.set_lines(1);
    on_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    on_label.set_can_target(false);
    sub.add_overlay(&on_label);

    txt.append(&sub);
    card.append(&txt);

    apply_state(
        &card,
        &switch,
        load_clipboard_config().enabled,
        &off_caption,
        &on_caption,
    );

    let stretch_timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    let press_card = card.clone();
    let press_timer = stretch_timer.clone();
    let press = gtk4::GestureClick::new();
    press.set_button(1);
    switch.add_controller(press.clone());
    press.connect_pressed(move |_, _, _, _| {
        if !animations_enabled {
            return;
        }
        if let Some(source) = press_timer.borrow_mut().take() {
            source.remove();
        }
        press_card.add_css_class("is-stretch");

        let card_for_timer = press_card.clone();
        let slot = press_timer.clone();
        let source = glib::timeout_add_local_once(Duration::from_millis(STRETCH_MS), move || {
            card_for_timer.remove_css_class("is-stretch");
            *slot.borrow_mut() = None;
        });
        *press_timer.borrow_mut() = Some(source);
    });

    let click_card = card.clone();
    let click_switch = switch.clone();
    let click_off = off_caption.clone();
    let click_on = on_caption.clone();
    switch.connect_clicked(move |_| {
        let mut config = load_clipboard_config();
        config.enabled = !config.enabled;
        save_clipboard_config(&config);
        apply_state(
            &click_card,
            &click_switch,
            config.enabled,
            &click_off,
            &click_on,
        );
    });

    section.upcast()
}
