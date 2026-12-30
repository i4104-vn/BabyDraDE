use super::volume_popover::create_volume_menu_button;
use crate::application::commands::topbar::{
    AudioCommandHandler, SetMutedCommand, SetVolumeCommand,
};
use crate::application::ports::{AudioCommandPort, AudioReadPort};
use common::enums::MuteState;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::components::{create_slider_header, PillSlider};
use ui_kit::icons::{get_icon_colored, set_image_from_icon, volume_icon_for};

fn update_topbar_volume_state(vol_icon: &gtk4::Image, vol: f64, mute: MuteState) {
    set_image_from_icon(
        vol_icon,
        volume_icon_for(vol, matches!(mute, MuteState::Muted)),
        14,
    );
}

fn render_mute_icon(container: &gtk4::Box, muted: bool) {
    if let Some(old) = container.first_child() {
        container.remove(&old);
    }
    let name = if muted { "volume-mute" } else { "volume" };
    let icon_widget = get_icon_colored(name, 16, "#ffffff");
    icon_widget.add_css_class("slider-icon");
    container.append(&icon_widget);
}

fn build_mute_button(
    audio_handler: &Arc<AudioCommandHandler>,
    muted_state: &Rc<Cell<bool>>,
    current_val: &Rc<Cell<f64>>,
    vol_icon: &gtk4::Image,
    icon_container: &gtk4::Box,
) -> gtk4::Button {
    let mute_btn = gtk4::Button::new();
    mute_btn.add_css_class("slider-overlay-mute-btn");
    mute_btn.set_child(Some(icon_container));
    mute_btn.set_halign(gtk4::Align::Start);
    mute_btn.set_valign(gtk4::Align::Center);
    mute_btn.set_margin_start(10);
    mute_btn.set_can_focus(false);
    mute_btn.set_focus_on_click(false);

    let icon_container_c = icon_container.clone();
    let muted_state_c = muted_state.clone();
    let vol_icon_c = vol_icon.clone();
    let current_val_c = current_val.clone();
    let audio_handler_c = audio_handler.clone();
    mute_btn.connect_clicked(move |_| {
        let new_mute = !muted_state_c.get();
        let mute_enum = if new_mute {
            MuteState::Muted
        } else {
            MuteState::Unmuted
        };
        muted_state_c.set(new_mute);
        audio_handler_c.set_muted(SetMutedCommand { mute: mute_enum });
        render_mute_icon(&icon_container_c, new_mute);
        update_topbar_volume_state(&vol_icon_c, current_val_c.get(), mute_enum);
    });
    render_mute_icon(icon_container, muted_state.get());
    mute_btn
}

pub fn create_volume_row(
    on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
    vol_icon: gtk4::Image,
    reader: Arc<dyn AudioReadPort>,
    commands: Arc<dyn AudioCommandPort>,
) -> gtk4::Box {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    main_box.add_css_class("control-slider-card");

    let initial_state = reader.volume_state();
    let initial_val = initial_state.volume();
    let current_val = Rc::new(Cell::new(initial_val));
    let (header_box, value_label) = create_slider_header(&trans("volume.title"), initial_val);
    let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let icon_container = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    icon_container.set_valign(gtk4::Align::Center);
    let muted_state = Rc::new(Cell::new(initial_state.muted()));
    let audio_handler = Arc::new(AudioCommandHandler::new(commands));

    let mute_btn = build_mute_button(
        &audio_handler,
        &muted_state,
        &current_val,
        &vol_icon,
        &icon_container,
    );

    let slider = PillSlider::new(initial_val, |_| {});
    slider.bind_label(&value_label);
    slider.add_scroll_to(&row_box);

    let vol_icon_c = vol_icon;
    let icon_container_c = icon_container;
    let muted_state_c = muted_state;
    let current_val_c = current_val;
    slider.connect_debounced(80, move |val| {
        current_val_c.set(val);
        audio_handler.set_volume(SetVolumeCommand { volume: val });
        if val > 0.0 && muted_state_c.get() {
            audio_handler.set_muted(SetMutedCommand {
                mute: MuteState::Unmuted,
            });
            muted_state_c.set(false);
            render_mute_icon(&icon_container_c, false);
        }
        let mute_enum = if muted_state_c.get() {
            MuteState::Muted
        } else {
            MuteState::Unmuted
        };
        update_topbar_volume_state(&vol_icon_c, val, mute_enum);
    });

    let menu_btn = create_volume_menu_button(on_popover_toggled, reader.as_ref());

    let overlay = gtk4::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_valign(gtk4::Align::Center);
    overlay.set_child(Some(&slider.container));
    overlay.add_overlay(&mute_btn);

    row_box.append(&overlay);
    row_box.append(&menu_btn);

    main_box.append(&header_box);
    main_box.append(&row_box);

    main_box
}
