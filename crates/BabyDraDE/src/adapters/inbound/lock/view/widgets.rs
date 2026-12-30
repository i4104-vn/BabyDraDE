use super::super::runtime::media::MediaArt;
use super::media_card::build_media_page;
use super::wallpaper::build_avatar_widget;
use crate::application::ports::DesktopPort;
use animation::gtk::GpuLayerBox;
use common::constants::lock::{LOCK_AVATAR_SIZE, LOCK_CLOCK_INTERVAL_SECONDS};
use gtk4::prelude::*;
use services::i18n::trans;
use std::rc::Rc;

pub(in crate::adapters::inbound::lock) struct PrimaryCard {
    pub(in crate::adapters::inbound::lock) card_layer: GpuLayerBox,
    pub(in crate::adapters::inbound::lock) card_box: gtk4::Box,
    pub(in crate::adapters::inbound::lock) entry_layer: GpuLayerBox,
    pub(in crate::adapters::inbound::lock) entry: gtk4::PasswordEntry,
    pub(in crate::adapters::inbound::lock) status_label: gtk4::Label,
    pub(in crate::adapters::inbound::lock) password_page: GpuLayerBox,
    pub(in crate::adapters::inbound::lock) media_page: GpuLayerBox,
    pub(in crate::adapters::inbound::lock) media_art: Rc<MediaArt>,
    pub(in crate::adapters::inbound::lock) media_title: gtk4::Label,
    pub(in crate::adapters::inbound::lock) media_artist: gtk4::Label,
    pub(in crate::adapters::inbound::lock) media_progress: gtk4::ProgressBar,
    pub(in crate::adapters::inbound::lock) media_position: gtk4::Label,
    pub(in crate::adapters::inbound::lock) media_length: gtk4::Label,
    pub(in crate::adapters::inbound::lock) media_prev_btn: gtk4::Button,
    pub(in crate::adapters::inbound::lock) media_next_btn: gtk4::Button,
}

pub(super) fn build_clock_labels() -> (gtk4::Label, gtk4::Label) {
    let clock_label = gtk4::Label::new(None);
    clock_label.add_css_class("lock-clock");

    let date_label = gtk4::Label::new(None);
    date_label.add_css_class("lock-date");

    (clock_label, date_label)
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

    let entry_layer = GpuLayerBox::new(&entry);
    entry_layer.set_halign(gtk4::Align::Center);
    entry_layer.set_margin_top(10);
    entry_layer.set_visible(false);

    let entry_slot = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    entry_slot.add_css_class("lock-entry-slot");
    entry_slot.set_halign(gtk4::Align::Center);
    entry_slot.append(&entry_layer);
    password_page.append(&entry_slot);

    let status_label = gtk4::Label::new(Some(&trans("lock.status")));
    status_label.add_css_class("lock-status");
    status_label.set_margin_top(10);
    status_label.set_margin_bottom(32);
    password_page.append(&status_label);

    let media = build_media_page();

    let password_layer = GpuLayerBox::new(&password_page);
    password_layer.set_halign(gtk4::Align::Center);
    password_layer.set_valign(gtk4::Align::Center);

    let views = gtk4::Overlay::new();
    views.set_halign(gtk4::Align::Center);
    views.set_valign(gtk4::Align::Center);
    views.set_child(Some(&password_layer));
    views.add_overlay(&media.layer);
    views.set_measure_overlay(&media.layer, true);

    clock_label.set_margin_top(36);
    date_label.set_margin_top(4);

    card_box.append(clock_label);
    card_box.append(date_label);
    card_box.append(&views);

    let card_layer = GpuLayerBox::new(&card_box);
    card_layer.set_valign(gtk4::Align::Center);
    card_layer.set_halign(gtk4::Align::Center);

    PrimaryCard {
        card_layer,
        card_box,
        entry_layer,
        entry,
        status_label,
        password_page: password_layer,
        media_page: media.layer,
        media_art: media.art,
        media_title: media.title,
        media_artist: media.artist,
        media_progress: media.progress,
        media_position: media.position,
        media_length: media.length,
        media_prev_btn: media.prev_btn,
        media_next_btn: media.next_btn,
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
