use super::media::{build_art_area, MediaArt};
use super::wallpaper::build_avatar_widget;
use crate::application::ports::DesktopPort;
use common::constants::lock::{
    LOCK_AVATAR_SIZE, LOCK_CLOCK_INTERVAL_SECONDS, LOCK_ENTRY_REVEAL_MS, LOCK_VIEW_TRANSITION_MS,
};
use gtk4::prelude::*;
use services::i18n::trans;
use std::rc::Rc;
use ui_kit::icons::get_icon;

pub(super) struct PrimaryCard {
    pub(super) card_box: gtk4::Box,
    pub(super) entry: gtk4::PasswordEntry,
    pub(super) status_label: gtk4::Label,
    pub(super) stack: gtk4::Stack,
    pub(super) entry_revealer: gtk4::Revealer,
    pub(super) media_art: Rc<MediaArt>,
    pub(super) media_title: gtk4::Label,
    pub(super) media_artist: gtk4::Label,
    pub(super) media_progress: gtk4::ProgressBar,
    pub(super) media_position: gtk4::Label,
    pub(super) media_length: gtk4::Label,
    pub(super) media_prev_btn: gtk4::Button,
    pub(super) media_next_btn: gtk4::Button,
}

pub(super) fn build_clock_labels() -> (gtk4::Label, gtk4::Label) {
    let clock_label = gtk4::Label::new(None);
    clock_label.add_css_class("lock-clock");

    let date_label = gtk4::Label::new(None);
    date_label.add_css_class("lock-date");

    (clock_label, date_label)
}

fn media_button(icon: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("lock-media-btn");
    button.set_cursor_from_name(Some("pointer"));
    button.set_valign(gtk4::Align::Center);
    button.set_child(Some(&get_icon(icon, 22)));
    button
}

pub(super) fn build_primary_card(
    clock_label: &gtk4::Label,
    date_label: &gtk4::Label,
    desktop: &dyn DesktopPort,
) -> PrimaryCard {
    let card_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card_box.add_css_class("lock-card");
    card_box.set_valign(gtk4::Align::Center);
    card_box.set_halign(gtk4::Align::Center);

    let password_page = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    password_page.set_halign(gtk4::Align::Center);
    password_page.set_valign(gtk4::Align::Center);

    let avatar_widget = build_avatar_widget(LOCK_AVATAR_SIZE, desktop);
    avatar_widget.set_margin_top(20);
    password_page.append(&avatar_widget);

    let username = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let user_label = gtk4::Label::new(Some(&username));
    user_label.add_css_class("lock-username");
    user_label.set_margin_top(14);
    password_page.append(&user_label);

    let entry = gtk4::PasswordEntry::new();
    entry.set_placeholder_text(Some(&trans("lock.placeholder")));
    entry.set_alignment(0.5);
    entry.add_css_class("lock-input");
    entry.set_halign(gtk4::Align::Center);
    entry.set_margin_top(10);

    let entry_revealer = gtk4::Revealer::new();
    entry_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideUp);
    entry_revealer.set_transition_duration(LOCK_ENTRY_REVEAL_MS);
    entry_revealer.set_reveal_child(false);
    entry_revealer.set_child(Some(&entry));
    password_page.append(&entry_revealer);

    let status_label = gtk4::Label::new(Some(&trans("lock.status")));
    status_label.add_css_class("lock-status");
    status_label.set_margin_top(10);
    status_label.set_margin_bottom(32);
    password_page.append(&status_label);

    let media_page = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    media_page.set_halign(gtk4::Align::Center);
    media_page.set_valign(gtk4::Align::Center);

    let media_art = build_art_area();
    media_art.area.set_margin_top(20);
    media_page.append(&media_art.area);

    let media_title = gtk4::Label::new(None);
    media_title.add_css_class("lock-media-title");
    media_title.set_halign(gtk4::Align::Center);
    media_title.set_justify(gtk4::Justification::Center);
    media_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    media_title.set_max_width_chars(28);
    media_title.set_margin_top(14);
    media_page.append(&media_title);

    let media_artist = gtk4::Label::new(None);
    media_artist.add_css_class("lock-media-artist");
    media_artist.set_halign(gtk4::Align::Center);
    media_artist.set_justify(gtk4::Justification::Center);
    media_artist.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    media_artist.set_max_width_chars(32);
    media_page.append(&media_artist);

    let timeline_column = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    timeline_column.set_halign(gtk4::Align::Center);
    timeline_column.set_margin_top(10);
    timeline_column.set_margin_bottom(32);

    let timeline_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    timeline_row.set_halign(gtk4::Align::Center);
    timeline_row.set_valign(gtk4::Align::Center);

    let media_prev_btn = media_button("previous");
    let media_next_btn = media_button("next");

    let media_progress = gtk4::ProgressBar::new();
    media_progress.add_css_class("lock-media-progress");
    media_progress.set_fraction(0.0);
    media_progress.set_size_request(220, -1);
    media_progress.set_valign(gtk4::Align::Center);

    timeline_row.append(&media_prev_btn);
    timeline_row.append(&media_progress);
    timeline_row.append(&media_next_btn);
    timeline_column.append(&timeline_row);

    let media_position = gtk4::Label::new(Some("0:00"));
    media_position.add_css_class("lock-media-time");
    media_position.set_halign(gtk4::Align::Start);
    let media_length = gtk4::Label::new(Some("0:00"));
    media_length.add_css_class("lock-media-time");
    media_length.set_halign(gtk4::Align::End);
    let time_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    time_row.set_margin_start(56);
    time_row.set_margin_end(56);
    time_row.append(&media_position);
    let time_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    time_spacer.set_hexpand(true);
    time_row.append(&time_spacer);
    time_row.append(&media_length);
    timeline_column.append(&time_row);

    media_page.append(&timeline_column);

    let stack = gtk4::Stack::new();
    stack.set_transition_duration(LOCK_VIEW_TRANSITION_MS);
    stack.set_halign(gtk4::Align::Center);
    stack.set_valign(gtk4::Align::Center);
    stack.add_named(&password_page, Some("password"));
    stack.add_named(&media_page, Some("media"));
    stack.set_visible_child_name("password");

    clock_label.set_margin_top(36);
    date_label.set_margin_top(4);

    card_box.append(clock_label);
    card_box.append(date_label);
    card_box.append(&stack);

    PrimaryCard {
        card_box,
        entry,
        status_label,
        stack,
        entry_revealer,
        media_art,
        media_title,
        media_artist,
        media_progress,
        media_position,
        media_length,
        media_prev_btn,
        media_next_btn,
    }
}

pub(super) fn setup_clock_timer(clock_label: &gtk4::Label, date_label: &gtk4::Label) {
    let update = |cl: &gtk4::Label, dl: &gtk4::Label| {
        let now = chrono::Local::now();
        let time = now.format("%H:%M").to_string();
        let date = now.format("%A, %B %d").to_string();
        cl.set_text(&time);
        dl.set_text(&date);
    };
    update(clock_label, date_label);

    let cl = clock_label.clone();
    let dl = date_label.clone();
    glib::timeout_add_seconds_local(LOCK_CLOCK_INTERVAL_SECONDS, move || {
        let now = chrono::Local::now();
        let time = now.format("%H:%M").to_string();
        let date = now.format("%A, %B %d").to_string();
        cl.set_text(&time);
        dl.set_text(&date);
        glib::ControlFlow::Continue
    });
}
