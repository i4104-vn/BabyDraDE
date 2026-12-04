use gtk4::prelude::*;
use gtk4::{Align, Button, DropDown, Label, Orientation, Switch};
use ui_kit::components::{create_icon_button, IconButtonContext};
use ui_kit::icons::get_icon;

use super::row::setting_row;

pub struct SettingsCardWidgets {
    pub card: gtk4::Box,
    pub action_row: gtk4::Box,
    pub mode_dropdown: DropDown,
    pub output_dropdown: DropDown,
    pub display_output_row: gtk4::Box,
    pub output_names: Vec<String>,
    pub area_row: gtk4::Box,
    pub area_label: Label,
    pub area_button: Button,
    pub resolution: DropDown,
    pub framerate: DropDown,
    pub format: DropDown,
    pub hdr: Switch,
    pub audio: Switch,
    pub audio_device_row: gtk4::Box,
    pub audio_device: DropDown,
    pub audio_device_names: Vec<String>,
    pub codec: DropDown,
    pub start_button: Button,
    pub open_folder: Button,
}

pub fn create_settings_card() -> SettingsCardWidgets {
    let settings = gtk4::Box::new(Orientation::Vertical, 4);
    settings.add_css_class("recording-settings-card");

    let mode_dropdown = DropDown::from_strings(&[
        &services::i18n::trans("recorder.mode_fullscreen"),
        &services::i18n::trans("recorder.mode_display"),
        &services::i18n::trans("recorder.mode_area"),
    ]);

    let output_names =
        crate::modules::shell::topbar::island::features::recording::service::display_output_names();
    let output_refs: Vec<&str> = output_names.iter().map(String::as_str).collect();
    let output_dropdown = DropDown::from_strings(&output_refs);

    let area_button_box = gtk4::Box::new(Orientation::Horizontal, 6);
    area_button_box.set_valign(Align::Center);
    let area_icon = get_icon("rect", 13);
    area_icon.set_valign(Align::Center);
    let area_btn_label = Label::new(Some(&services::i18n::trans("recorder.select_area_btn")));
    area_btn_label.set_valign(Align::Center);
    area_button_box.append(&area_icon);
    area_button_box.append(&area_btn_label);

    let area_button = Button::new();
    area_button.set_child(Some(&area_button_box));
    area_button.add_css_class("recording-area-btn");
    let area_label = Label::new(Some(&services::i18n::trans("recorder.no_area_selected")));
    area_label.add_css_class("recording-area-label");
    let area_box = gtk4::Box::new(Orientation::Horizontal, 8);
    area_box.set_valign(Align::Center);
    area_box.append(&area_button);
    area_box.append(&area_label);

    let mode_row = setting_row(
        "th-large",
        &services::i18n::trans("recorder.mode_header"),
        &mode_dropdown,
    );
    let display_output_row = setting_row(
        "display",
        &services::i18n::trans("recorder.display_output"),
        &output_dropdown,
    );
    display_output_row.set_visible(false);
    let area_row = setting_row(
        "rect",
        &services::i18n::trans("recorder.mode_area"),
        &area_box,
    );
    area_row.set_visible(false);
    settings.append(&mode_row);
    settings.append(&display_output_row);
    settings.append(&area_row);

    let resolution = DropDown::from_strings(&[
        &services::i18n::trans("recorder.resolution_native"),
        "1080p (1920x1080)",
        "720p (1280x720)",
        "480p (854x480)",
    ]);
    let framerate = DropDown::from_strings(&["90 FPS", "60 FPS", "30 FPS", "24 FPS"]);
    let format = DropDown::from_strings(&["MP4 (H.264)", "MKV (H.264)", "WebM (VP9)"]);
    let codec =
        DropDown::from_strings(&["Default", "H.264 (libx264)", "H.264 VA-API (h264_vaapi)"]);
    let hdr = Switch::new();
    let audio = Switch::new();

    let audio_device_names = vec!["default".to_string()];
    let audio_device_refs: Vec<&str> = audio_device_names.iter().map(String::as_str).collect();
    let audio_device = DropDown::from_strings(&audio_device_refs);
    audio_device.set_sensitive(false);
    let audio_device_row = setting_row(
        "volume",
        &services::i18n::trans("recorder.audio_device"),
        &audio_device,
    );
    audio_device_row.set_visible(false);

    settings.append(&setting_row(
        "display",
        &services::i18n::trans("recorder.resolution"),
        &resolution,
    ));
    settings.append(&setting_row(
        "activity",
        &services::i18n::trans("recorder.framerate"),
        &framerate,
    ));
    settings.append(&setting_row(
        "sliders",
        &services::i18n::trans("recorder.format"),
        &format,
    ));
    settings.append(&setting_row(
        "cog",
        &services::i18n::trans("recorder.codec"),
        &codec,
    ));
    settings.append(&setting_row(
        "sun",
        &services::i18n::trans("recorder.hdr_toggle"),
        &hdr,
    ));
    settings.append(&setting_row(
        "microphone",
        &services::i18n::trans("recorder.audio_toggle"),
        &audio,
    ));
    settings.append(&audio_device_row);

    let action_row = gtk4::Box::new(Orientation::Horizontal, 8);
    action_row.add_css_class("recording-action-row");
    action_row.set_halign(Align::End);
    action_row.set_margin_top(8);

    let open_folder = create_icon_button(IconButtonContext {
        icon_name: "folder",
        size: 18,
        classes: &["connect-pill-btn"],
        tooltip: Some(&services::i18n::trans("recorder.open_folder")),
        on_click: || {},
    });
    let start_button = create_icon_button(IconButtonContext {
        icon_name: "camera",
        size: 18,
        classes: &["suggested-action"],
        tooltip: Some(&services::i18n::trans("recorder.start")),
        on_click: || {},
    });
    action_row.append(&open_folder);
    action_row.append(&start_button);

    SettingsCardWidgets {
        card: settings,
        action_row,
        mode_dropdown,
        output_dropdown,
        display_output_row,
        output_names,
        area_row,
        area_label,
        area_button,
        resolution,
        framerate,
        format,
        hdr,
        audio,
        audio_device_row,
        audio_device,
        audio_device_names,
        codec,
        start_button,
        open_folder,
    }
}
