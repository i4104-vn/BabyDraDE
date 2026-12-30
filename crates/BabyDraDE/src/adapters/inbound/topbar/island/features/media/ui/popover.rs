use crate::adapters::inbound::topbar::island::ui::IslandPopover;
use crate::application::ports::TopbarCommandPort;
use gtk4::prelude::*;
use std::ops::Deref;
use std::sync::Arc;
use ui_kit::icons::get_icon;

#[derive(Clone)]
pub struct MediaPopover {
    pub base: IslandPopover,
    pub title: gtk4::Label,
    pub artist: gtk4::Label,
    pub art_container: gtk4::Picture,
    pub app_name: gtk4::Label,
    pub play_btn_icon: gtk4::Image,
    pub _progress_container: gtk4::Box,
    pub progress_bar: gtk4::ProgressBar,
    pub position_lbl: gtk4::Label,
    pub length_lbl: gtk4::Label,
}

impl Deref for MediaPopover {
    type Target = IslandPopover;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

fn build_progress_section() -> (gtk4::Box, gtk4::ProgressBar, gtk4::Label, gtk4::Label) {
    let progress_container = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .css_classes(["media-popover-progress-container"])
        .margin_start(16)
        .margin_end(16)
        .margin_top(10)
        .margin_bottom(6)
        .build();
    let progress_bar = gtk4::ProgressBar::builder()
        .fraction(0.0)
        .css_classes(["media-popover-progress-bar"])
        .build();
    let time_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    time_box.add_css_class("media-popover-time-box");
    let position_lbl = gtk4::Label::builder()
        .label("0:00")
        .css_classes(["media-popover-time-label"])
        .halign(gtk4::Align::Start)
        .build();
    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    let length_lbl = gtk4::Label::builder()
        .label("0:00")
        .css_classes(["media-popover-time-label"])
        .halign(gtk4::Align::End)
        .build();
    time_box.append(&position_lbl);
    time_box.append(&spacer);
    time_box.append(&length_lbl);
    progress_container.append(&progress_bar);
    progress_container.append(&time_box);
    (progress_container, progress_bar, position_lbl, length_lbl)
}

fn build_controls_row(commands: Arc<dyn TopbarCommandPort>) -> (gtk4::Box, gtk4::Image) {
    let controls = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(18)
        .halign(gtk4::Align::Center)
        .css_classes(["media-popover-controls"])
        .build();

    let prev = gtk4::Button::new();
    prev.add_css_class("media-control-btn");
    prev.set_child(Some(&get_icon("previous", 16)));
    let previous_commands = commands.clone();
    prev.connect_clicked(move |_| previous_commands.control_media("previous"));
    controls.append(&prev);

    let play_btn_icon = get_icon("play", 22);
    let play = gtk4::Button::new();
    play.add_css_class("media-control-btn");
    play.set_child(Some(&play_btn_icon));
    let play_commands = commands.clone();
    play.connect_clicked(move |_| play_commands.control_media("play-pause"));
    controls.append(&play);

    let next = gtk4::Button::new();
    next.add_css_class("media-control-btn");
    next.set_child(Some(&get_icon("next", 16)));
    next.connect_clicked(move |_| commands.control_media("next"));
    controls.append(&next);
    (controls, play_btn_icon)
}

impl MediaPopover {
    pub fn new(capsule: &gtk4::Box, commands: Arc<dyn TopbarCommandPort>) -> Self {
        let base = IslandPopover::new_slide(capsule, "media-popover", "media-popover-box", 450);

        let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        header.add_css_class("media-popover-header");
        header.set_valign(gtk4::Align::Center);
        let app_name = gtk4::Label::builder()
            .label("Music Player")
            .css_classes(["media-popover-app-name", "tile-title"])
            .build();
        header.append(&get_icon("logo", 14));
        header.append(&app_name);
        base.popover_box.append(&header);

        let art_container = gtk4::Picture::new();
        art_container.add_css_class("media-popover-art");
        art_container.set_width_request(120);
        base.popover_box.append(&art_container);

        let title = gtk4::Label::builder()
            .label("Unknown title")
            .css_classes(["media-popover-title"])
            .halign(gtk4::Align::Center)
            .justify(gtk4::Justification::Center)
            .wrap(true)
            .max_width_chars(25)
            .build();
        let artist = gtk4::Label::builder()
            .label("Unknown artist")
            .css_classes(["media-popover-artist", "tile-subtitle"])
            .halign(gtk4::Align::Center)
            .justify(gtk4::Justification::Center)
            .wrap(true)
            .max_width_chars(30)
            .build();
        base.popover_box.append(&title);
        base.popover_box.append(&artist);

        let (progress_container, progress_bar, position_lbl, length_lbl) = build_progress_section();
        base.popover_box.append(&progress_container);

        let (controls, play_btn_icon) = build_controls_row(commands);
        base.popover_box.append(&controls);

        Self {
            base,
            title,
            artist,
            art_container,
            app_name,
            play_btn_icon,
            _progress_container: progress_container,
            progress_bar,
            position_lbl,
            length_lbl,
        }
    }
}
