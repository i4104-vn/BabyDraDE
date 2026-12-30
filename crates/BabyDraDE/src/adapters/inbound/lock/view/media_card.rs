use super::super::runtime::media::{build_art_area, MediaArt};
use animation::gtk::GpuLayerBox;
use gtk4::prelude::*;
use std::rc::Rc;
use ui_kit::icons::get_icon;

fn media_button(icon: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("lock-media-btn");
    button.set_cursor_from_name(Some("pointer"));
    button.set_valign(gtk4::Align::Center);
    button.set_child(Some(&get_icon(icon, 18)));
    button
}

pub(super) struct MediaCardWidgets {
    pub(super) layer: GpuLayerBox,
    pub(super) art: Rc<MediaArt>,
    pub(super) title: gtk4::Label,
    pub(super) artist: gtk4::Label,
    pub(super) progress: gtk4::ProgressBar,
    pub(super) position: gtk4::Label,
    pub(super) length: gtk4::Label,
    pub(super) prev_btn: gtk4::Button,
    pub(super) next_btn: gtk4::Button,
}

pub(super) fn build_media_page() -> MediaCardWidgets {
    let media_page = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    media_page.set_halign(gtk4::Align::Center);
    media_page.set_valign(gtk4::Align::Center);

    let media_art = build_art_area();
    media_art.area.set_margin_top(8);
    media_page.append(&media_art.area);

    let media_title = gtk4::Label::new(None);
    media_title.add_css_class("lock-media-title");
    media_title.set_halign(gtk4::Align::Center);
    media_title.set_justify(gtk4::Justification::Center);
    media_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    media_title.set_max_width_chars(24);
    media_title.set_margin_top(4);
    media_title.set_margin_start(24);
    media_title.set_margin_end(24);
    media_page.append(&media_title);

    let media_artist = gtk4::Label::new(None);
    media_artist.add_css_class("lock-media-artist");
    media_artist.set_halign(gtk4::Align::Center);
    media_artist.set_justify(gtk4::Justification::Center);
    media_artist.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    media_artist.set_max_width_chars(28);
    media_artist.set_margin_start(24);
    media_artist.set_margin_end(24);
    media_page.append(&media_artist);

    let timeline_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    timeline_row.set_halign(gtk4::Align::Center);
    timeline_row.set_valign(gtk4::Align::Center);
    timeline_row.set_margin_top(12);
    timeline_row.set_margin_bottom(28);
    timeline_row.set_margin_start(24);
    timeline_row.set_margin_end(24);

    let media_prev_btn = media_button("previous");
    let media_next_btn = media_button("next");

    let progress_column = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    progress_column.set_valign(gtk4::Align::Center);
    progress_column.set_size_request(200, -1);

    let media_progress = gtk4::ProgressBar::new();
    media_progress.add_css_class("lock-media-progress");
    media_progress.set_fraction(0.0);
    media_progress.set_hexpand(true);
    media_progress.set_valign(gtk4::Align::Center);
    progress_column.append(&media_progress);

    let media_position = gtk4::Label::new(Some("0:00"));
    media_position.add_css_class("lock-media-time");
    media_position.set_halign(gtk4::Align::Start);
    let media_length = gtk4::Label::new(Some("0:00"));
    media_length.add_css_class("lock-media-time");
    media_length.set_halign(gtk4::Align::End);

    let time_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    time_row.append(&media_position);
    let time_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    time_spacer.set_hexpand(true);
    time_row.append(&time_spacer);
    time_row.append(&media_length);
    progress_column.append(&time_row);

    timeline_row.append(&media_prev_btn);
    timeline_row.append(&progress_column);
    timeline_row.append(&media_next_btn);
    media_page.append(&timeline_row);

    let layer = GpuLayerBox::new(&media_page);
    layer.set_halign(gtk4::Align::Center);
    layer.set_valign(gtk4::Align::Center);
    layer.set_visible(false);

    MediaCardWidgets {
        layer,
        art: media_art,
        title: media_title,
        artist: media_artist,
        progress: media_progress,
        position: media_position,
        length: media_length,
        prev_btn: media_prev_btn,
        next_btn: media_next_btn,
    }
}
