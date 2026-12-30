use common::constants::tools::{
    SOUND_HEAD_SPACING as HEAD_SPACING, SOUND_ICON_SIZE as ICON_SIZE,
    SOUND_TEXT_SPACING as TEXT_SPACING, TEST_SOUND_FEEDBACK_MS,
};
use common::enums::SwitchCheckedState;
use gtk4::prelude::*;
use services::i18n::trans;
use std::rc::Rc;

fn apply_switch_state(switch: &gtk4::Button, item: &gtk4::Box, state: SwitchCheckedState) {
    if matches!(state, SwitchCheckedState::Checked) {
        switch.add_css_class("is-checked");
        item.remove_css_class("is-off");
    } else {
        switch.remove_css_class("is-checked");
        item.add_css_class("is-off");
    }
}

fn refresh_badge(badge: &gtk4::Label, switches: &[gtk4::Button]) {
    let on = switches
        .iter()
        .filter(|switch| switch.has_css_class("is-checked"))
        .count();
    let text = if on == 0 {
        format!(
            "{} {}",
            trans("settings.general_tab_all"),
            trans("settings.off").to_lowercase()
        )
    } else {
        format!("{} {}", on, trans("settings.on").to_lowercase())
    };
    badge.set_label(&text);
}

fn switch_row(
    icon_name: &str,
    gradient_class: &str,
    title_key: &str,
    desc_key: &str,
    initially_checked: bool,
    animations: bool,
) -> (gtk4::Box, gtk4::Button) {
    let item = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    item.add_css_class("u023-item");

    let head = gtk4::Box::new(gtk4::Orientation::Horizontal, HEAD_SPACING);
    head.add_css_class("u023-head");

    let icon_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    icon_box.add_css_class("u023-ic");
    icon_box.add_css_class(gradient_class);
    icon_box.set_halign(gtk4::Align::Center);
    icon_box.set_valign(gtk4::Align::Center);
    let icon = ui_kit::get_icon(icon_name, ICON_SIZE);
    icon.set_halign(gtk4::Align::Center);
    icon.set_valign(gtk4::Align::Center);
    icon_box.append(&icon);
    head.append(&icon_box);

    let text = gtk4::Box::new(gtk4::Orientation::Vertical, TEXT_SPACING);
    text.add_css_class("u023-t");
    text.set_hexpand(true);
    let title = gtk4::Label::new(Some(&trans(title_key)));
    title.add_css_class("u023-t-title");
    title.set_xalign(0.0);
    text.append(&title);
    let desc = gtk4::Label::new(Some(&trans(desc_key)));
    desc.add_css_class("u023-t-desc");
    desc.set_xalign(0.0);
    desc.set_wrap(true);
    text.append(&desc);
    head.append(&text);

    let switch = gtk4::Button::new();
    switch.add_css_class("u023-sw");
    switch.set_valign(gtk4::Align::Center);
    let thumb = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    thumb.add_css_class("u023-thumb");
    thumb.set_halign(gtk4::Align::Start);
    thumb.set_valign(gtk4::Align::Center);
    switch.set_child(Some(&thumb));

    let initial_state = if initially_checked {
        SwitchCheckedState::Checked
    } else {
        SwitchCheckedState::Unchecked
    };
    apply_switch_state(&switch, &item, initial_state);

    if animations {
        switch.connect_state_flags_changed(|button, _| {
            if button.state_flags().contains(gtk4::StateFlags::ACTIVE) {
                button.add_css_class("is-pressed");
            } else {
                button.remove_css_class("is-pressed");
            }
        });
    }

    head.append(&switch);
    item.append(&head);
    (item, switch)
}

fn connect_toggle(
    switch: &gtk4::Button,
    item: &gtk4::Box,
    badge: &gtk4::Label,
    switches: &Rc<Vec<gtk4::Button>>,
    animations: bool,
) {
    let item = item.clone();
    let badge = badge.clone();
    let switches = Rc::clone(switches);
    switch.connect_clicked(move |button| {
        let checked = !button.has_css_class("is-checked");
        let next_state = if checked {
            SwitchCheckedState::Checked
        } else {
            SwitchCheckedState::Unchecked
        };
        apply_switch_state(button, &item, next_state);
        if animations {
            button.remove_css_class("is-pressed");
        }
        refresh_badge(&badge, &switches);
    });
}

pub(crate) fn build_sound_effects() -> gtk4::Widget {
    let animations =
        gtk4::Settings::default().is_none_or(|settings| settings.is_gtk_enable_animations());

    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    section.add_css_class("u023");
    if !animations {
        section.add_css_class("no-motion");
    }
    section.set_halign(gtk4::Align::Center);
    section.set_hexpand(false);
    section.set_tooltip_text(Some(&trans("settings.general_sound_effects_desc")));

    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    top.add_css_class("u023-top");
    let title = gtk4::Label::new(Some(&trans("settings.general_sound_effects")));
    title.add_css_class("u023-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);
    top.append(&title);
    let badge = gtk4::Label::new(None);
    badge.add_css_class("u023-badge");
    top.append(&badge);
    section.append(&top);

    let (event_item, event_switch) = switch_row(
        "bell",
        "u023-ic-event",
        "settings.general_event_sounds",
        "settings.general_event_sounds_desc",
        true,
        animations,
    );
    let (feedback_item, feedback_switch) = switch_row(
        "volume",
        "u023-ic-feedback",
        "settings.general_feedback_sounds",
        "settings.general_feedback_sounds_desc",
        false,
        animations,
    );

    let switches = Rc::new(vec![event_switch.clone(), feedback_switch.clone()]);
    connect_toggle(&event_switch, &event_item, &badge, &switches, animations);
    connect_toggle(
        &feedback_switch,
        &feedback_item,
        &badge,
        &switches,
        animations,
    );
    refresh_badge(&badge, &switches);

    section.append(&event_item);
    section.append(&feedback_item);

    let test_button = gtk4::Button::with_label(&trans("settings.general_test_sound"));
    test_button.add_css_class("u023-all");
    test_button.set_valign(gtk4::Align::End);
    test_button.set_tooltip_text(Some(&trans("settings.general_test_sound_desc")));
    let feedback_button = test_button.clone();
    test_button.connect_clicked(move |_| {
        tracing::debug!("sound effects: a test sound would play here");
        if animations {
            feedback_button.add_css_class("is-on");
            let button = feedback_button.clone();
            let _ = glib::timeout_add_local_once(
                std::time::Duration::from_millis(TEST_SOUND_FEEDBACK_MS),
                move || button.remove_css_class("is-on"),
            );
        }
    });
    section.append(&test_button);

    section.upcast()
}
