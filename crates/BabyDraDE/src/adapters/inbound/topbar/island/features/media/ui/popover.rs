use super::super::cava::CavaSource;
use super::vignette::build_edge_vignette;
use super::visualizer::create_popover_visualizer;
use crate::adapters::inbound::topbar::island::ui::IslandPopover;
use crate::application::ports::TopbarCommandPort;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::icons::get_icon_colored;

pub(super) const CARD_WIDTH: i32 = 300;
pub(super) const CARD_HEIGHT: i32 = 380;
const CONTROL_BUTTON_SIZE: i32 = 36;
const PLAY_BUTTON_SIZE: i32 = 42;
const CONTROL_ICON_SIZE: i32 = 13;
pub(super) const PLAY_ICON_SIZE: i32 = 20;

#[derive(Clone)]
pub struct MediaPopover {
    pub base: IslandPopover,
    pub title: gtk4::Label,
    pub artist: gtk4::Label,
    pub art_container: gtk4::Picture,
    pub art_frame: gtk4::ScrolledWindow,
    pub app_icon: gtk4::Image,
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

fn time_label(halign: gtk4::Align) -> gtk4::Label {
    gtk4::Label::builder()
        .label("0:00")
        .css_classes(["media-popover-time-label", "media-player-time-label"])
        .halign(halign)
        .build()
}

fn build_progress_section() -> (gtk4::Box, gtk4::ProgressBar, gtk4::Label, gtk4::Label) {
    let progress_container = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .css_classes(["media-popover-progress-container", "media-player-progress"])
        .build();
    let progress_bar = gtk4::ProgressBar::builder()
        .fraction(0.0)
        .css_classes(["media-popover-progress-bar", "media-player-progress-bar"])
        .build();
    let time_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    time_box.add_css_class("media-popover-time-box");
    let position_lbl = time_label(gtk4::Align::Start);
    let spacer = gtk4::Box::builder().hexpand(true).build();
    let length_lbl = time_label(gtk4::Align::End);
    time_box.append(&position_lbl);
    time_box.append(&spacer);
    time_box.append(&length_lbl);
    progress_container.append(&progress_bar);
    progress_container.append(&time_box);
    (progress_container, progress_bar, position_lbl, length_lbl)
}

fn control_button(
    size: i32,
    icon: &gtk4::Image,
    extra_class: Option<&str>,
    commands: Arc<dyn TopbarCommandPort>,
    action: &'static str,
) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("media-control-btn");
    button.add_css_class("media-player-control-btn");
    if let Some(class) = extra_class {
        button.add_css_class(class);
    }
    button.set_size_request(size, size);
    button.set_halign(gtk4::Align::Center);
    button.set_valign(gtk4::Align::Center);
    button.set_cursor_from_name(Some("pointer"));
    button.set_child(Some(icon));
    button.connect_clicked(move |_| commands.control_media(action));
    button
}

fn build_controls_row(commands: Arc<dyn TopbarCommandPort>) -> (gtk4::Box, gtk4::Image) {
    let controls = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(10)
        .halign(gtk4::Align::Center)
        .valign(gtk4::Align::Center)
        .css_classes(["media-popover-controls", "media-player-controls"])
        .build();

    let prev = control_button(
        CONTROL_BUTTON_SIZE,
        &get_icon_colored("previous", CONTROL_ICON_SIZE, "#ffffff"),
        None,
        commands.clone(),
        "previous",
    );
    let play_btn_icon = get_icon_colored("play", PLAY_ICON_SIZE, "#111111");
    let play = control_button(
        PLAY_BUTTON_SIZE,
        &play_btn_icon,
        Some("media-player-play-btn"),
        commands.clone(),
        "play-pause",
    );
    let next = control_button(
        CONTROL_BUTTON_SIZE,
        &get_icon_colored("next", CONTROL_ICON_SIZE, "#ffffff"),
        None,
        commands,
        "next",
    );
    controls.append(&prev);
    controls.append(&play);
    controls.append(&next);
    (controls, play_btn_icon)
}

fn text_label(text: &str, max_chars: i32, classes: &[&str]) -> gtk4::Label {
    gtk4::Label::builder()
        .label(text)
        .xalign(0.0)
        .ellipsize(gtk4::pango::EllipsizeMode::End)
        .max_width_chars(max_chars)
        .css_classes(classes)
        .build()
}

impl MediaPopover {
    pub fn new(
        capsule: &gtk4::Box,
        commands: Arc<dyn TopbarCommandPort>,
        cava_source: Rc<RefCell<CavaSource>>,
        playing_state: Rc<Cell<bool>>,
    ) -> Self {
        let base = IslandPopover::new_slide(capsule, "media-popover", "media-popover-box", 450);
        base.popover.add_css_class("media-player-popover");
        base.popover_box.add_css_class("media-player-card");
        base.popover_box.set_size_request(CARD_WIDTH, CARD_HEIGHT);

        let card = gtk4::Overlay::builder()
            .overflow(gtk4::Overflow::Hidden)
            .width_request(CARD_WIDTH)
            .height_request(CARD_HEIGHT)
            .css_classes(["media-player-overlay"])
            .build();
        card.set_size_request(CARD_WIDTH, CARD_HEIGHT);
        let art_container = gtk4::Picture::builder()
            .content_fit(gtk4::ContentFit::Contain)
            .can_shrink(true)
            .halign(gtk4::Align::Center)
            .valign(gtk4::Align::Start)
            .css_classes(["media-player-art"])
            .build();
        art_container.set_size_request(CARD_WIDTH, CARD_HEIGHT);
        let art_frame = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vscrollbar_policy(gtk4::PolicyType::Never)
            .propagate_natural_width(false)
            .propagate_natural_height(false)
            .min_content_width(CARD_WIDTH)
            .min_content_height(CARD_HEIGHT)
            .has_frame(false)
            .hexpand(true)
            .vexpand(true)
            .overflow(gtk4::Overflow::Hidden)
            .css_classes(["media-player-art-frame"])
            .build();
        art_frame.set_child(Some(&art_container));
        card.set_child(Some(&art_frame));
        card.add_overlay(&build_edge_vignette());
        // Keep the dark gradient below the cava so the bars stay visible while
        // the info widgets (added later) remain on top of both.
        let bottom_scrim = gtk4::Box::builder()
            .valign(gtk4::Align::End)
            .hexpand(true)
            .can_target(false)
            .css_classes(["media-player-bottom-scrim"])
            .build();
        bottom_scrim.set_size_request(CARD_WIDTH, CARD_HEIGHT * 3 / 4);
        card.add_overlay(&bottom_scrim);
        card.add_overlay(&create_popover_visualizer(cava_source, playing_state));

        let header = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(6)
            .halign(gtk4::Align::Start)
            .valign(gtk4::Align::Start)
            .margin_start(20)
            .margin_top(16)
            .css_classes(["media-popover-header", "media-player-header"])
            .build();
        let app_icon = gtk4::Image::from_icon_name("audio-x-generic");
        app_icon.set_pixel_size(14);
        let app_name = gtk4::Label::builder()
            .label("Music Player")
            .xalign(0.0)
            .css_classes([
                "media-popover-app-name",
                "tile-title",
                "media-player-app-name",
            ])
            .build();
        header.append(&app_icon);
        header.append(&app_name);
        card.add_overlay(&header);

        let bottom = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(4)
            .valign(gtk4::Align::End)
            .hexpand(true)
            .css_classes(["media-player-bottom"])
            .build();
        let title = text_label(
            "Unknown title",
            42,
            &["media-popover-title", "media-player-title"],
        );
        let artist = text_label(
            "Unknown artist",
            44,
            &[
                "media-popover-artist",
                "tile-subtitle",
                "media-player-artist",
            ],
        );
        bottom.append(&title);
        bottom.append(&artist);

        let (progress_container, progress_bar, position_lbl, length_lbl) = build_progress_section();
        bottom.append(&progress_container);
        let (controls, play_btn_icon) = build_controls_row(commands);
        bottom.append(&controls);
        card.add_overlay(&bottom);
        base.popover_box.append(&card);

        Self {
            base,
            title,
            artist,
            art_container,
            art_frame,
            app_icon,
            app_name,
            play_btn_icon,
            _progress_container: progress_container,
            progress_bar,
            position_lbl,
            length_lbl,
        }
    }

    pub(crate) fn set_artwork_dimensions(&self, width: i32, height: i32) {
        if width <= 0 || height <= 0 {
            return;
        }

        let scale = (CARD_WIDTH as f64 / width as f64).min(CARD_HEIGHT as f64 / height as f64);
        let fitted_width = (width as f64 * scale).round().max(1.0) as i32;
        let fitted_height = (height as f64 * scale).round().max(1.0) as i32;

        self.art_container
            .set_size_request(fitted_width, fitted_height);
        self.art_container.set_halign(gtk4::Align::Center);
        self.art_container.set_valign(gtk4::Align::Start);
        self.art_frame.vadjustment().set_value(0.0);
    }
}
