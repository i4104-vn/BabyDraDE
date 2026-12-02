use gtk4::prelude::*;
use services::i18n::trans;
use services::system::BatteryReader;

use super::battery::{build_battery_card, Profile};
use super::performance::build_performance_section;
use super::saver::build_saver_section;

pub(crate) fn build_power() -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    container.set_hexpand(true);
    container.set_vexpand(false);
    container.set_valign(gtk4::Align::Start);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.power_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_margin_bottom(4);
    container.append(&title_lbl);

    let battery_info = BatteryReader::new().read();
    let (battery_card, active_profile_val) =
        build_battery_card(battery_info.as_ref(), Profile::HighPerformance);

    container.append(&battery_card);
    container.append(&build_saver_section());
    container.append(&build_performance_section(active_profile_val));

    container.upcast()
}
