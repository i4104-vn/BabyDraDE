use super::rows::{build_category_header, build_network_row};
use crate::application::ports::{WifiNetwork, WifiPort};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

#[allow(clippy::too_many_arguments)]
pub(super) fn populate_wifi_list(
    list_box: &gtk4::ListBox,
    networks: &[WifiNetwork],
    enabled: bool,
    query: &str,
    pw_bar: &gtk4::Box,
    pw_entry: &gtk4::PasswordEntry,
    pending_ssid: &Rc<RefCell<Option<String>>>,
    on_reload: impl Fn() + Clone + 'static,
    wifi: Arc<dyn WifiPort>,
) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    if !enabled {
        let row = gtk4::ListBoxRow::new();
        row.set_selectable(false);
        let lbl = gtk4::Label::new(Some(&trans("settings.wifi_disabled")));
        lbl.add_css_class("settings-row-desc");
        lbl.set_margin_top(24);
        lbl.set_margin_bottom(24);
        row.set_child(Some(&lbl));
        list_box.append(&row);
        return;
    }

    let q = query.trim().to_ascii_lowercase();
    let filtered: Vec<&WifiNetwork> = networks
        .iter()
        .filter(|n| q.is_empty() || n.ssid.to_ascii_lowercase().contains(&q))
        .collect();

    if filtered.is_empty() {
        let row = gtk4::ListBoxRow::new();
        row.set_selectable(false);
        let lbl = gtk4::Label::new(Some(&trans("settings.wifi_no_networks")));
        lbl.add_css_class("settings-row-desc");
        lbl.set_margin_top(24);
        lbl.set_margin_bottom(24);
        row.set_child(Some(&lbl));
        list_box.append(&row);
        return;
    }

    let connected: Vec<&WifiNetwork> = filtered.iter().copied().filter(|n| n.active).collect();
    let saved: Vec<&WifiNetwork> = filtered
        .iter()
        .copied()
        .filter(|n| !n.active && n.saved)
        .collect();
    let available: Vec<&WifiNetwork> = filtered
        .iter()
        .copied()
        .filter(|n| !n.active && !n.saved)
        .collect();

    if !connected.is_empty() {
        list_box.append(&build_category_header(&trans("settings.wifi_connected")));
        for net in connected {
            list_box.append(&build_network_row(
                net,
                pw_bar,
                pw_entry,
                pending_ssid,
                on_reload.clone(),
                Arc::clone(&wifi),
            ));
        }
    }
    if !saved.is_empty() {
        list_box.append(&build_category_header(&trans("settings.wifi_saved")));
        for net in saved {
            list_box.append(&build_network_row(
                net,
                pw_bar,
                pw_entry,
                pending_ssid,
                on_reload.clone(),
                Arc::clone(&wifi),
            ));
        }
    }
    if !available.is_empty() {
        list_box.append(&build_category_header(&trans("settings.wifi_available")));
        for net in available {
            list_box.append(&build_network_row(
                net,
                pw_bar,
                pw_entry,
                pending_ssid,
                on_reload.clone(),
                Arc::clone(&wifi),
            ));
        }
    }
}
