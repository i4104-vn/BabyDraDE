use ui_kit::icons::{set_image_from_icon, volume_icon_for};

pub fn update_topbar_volume_state(vol_icon: &gtk4::Image, vol: f64, muted: bool) {
    set_image_from_icon(vol_icon, volume_icon_for(vol, muted), 14);
}
