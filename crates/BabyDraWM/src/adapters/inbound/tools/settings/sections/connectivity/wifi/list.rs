use super::rows::{build_category_header, build_network_row};
use crate::application::ports::{WifiNetwork, WifiPort};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub(super) struct WifiListContext<'a, F> {
    pub(super) list_box: &'a gtk4::ListBox,
    pub(super) pw_bar: &'a gtk4::Box,
    pub(super) pw_entry: &'a gtk4::PasswordEntry,
    pub(super) pending_ssid: &'a Rc<RefCell<Option<String>>>,
    pub(super) on_reload: F,
    pub(super) wifi: Arc<dyn WifiPort>,
}

pub(super) fn populate_wifi_list<F>(
    ctx: WifiListContext<'_, F>,
    networks: &[WifiNetwork],
    enabled: bool,
    query: &str,
) where
    F: Fn() + Clone + 'static,
{
    let WifiListContext {
        list_box,
        pw_bar,
        pw_entry,
        pending_ssid,
        on_reload,
        wifi,
    } = ctx;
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
