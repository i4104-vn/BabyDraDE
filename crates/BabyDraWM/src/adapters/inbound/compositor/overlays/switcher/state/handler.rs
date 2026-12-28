use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::window::{metadata, ops::is_window_exiting};
use crate::adapters::inbound::compositor::overlays::switcher::models::{
    step_target, AltTabEntry, AltTabSwitcher,
};
use animation::SwitcherMotion;
use common::enums::SwitcherDirection;
use common::{Easing, SWITCHER_SCROLL_DURATION};
use smithay::reexports::wayland_server::Resource;
use std::time::{Duration, Instant};

impl BabydraState {
    pub(crate) fn cycle_alt_tab(&mut self, direction: SwitcherDirection) {
        let backwards = direction == SwitcherDirection::Backward;
        if self
            .overlays
            .alt_tab_switcher
            .as_ref()
            .is_some_and(|switcher| switcher.closing)
        {
            return;
        }
        if let Some(mut switcher) = self.overlays.alt_tab_switcher.take() {
            switcher.hovered = None;
            let entries_before = switcher.entries.len();
            let selected_window = switcher
                .entries
                .get(switcher.selected_index)
                .map(|entry| entry.window.clone());
            self.cleanup_windows();
            let all_windows = self.windows.clone();
            switcher
                .entries
                .retain(|entry| all_windows.iter().any(|window| window == &entry.window));
            let entries_changed = switcher.entries.len() != entries_before;

            if switcher.entries.is_empty() {
                return;
            }

            let direction = if backwards { -1.0 } else { 1.0 };

            if switcher.entries.len() == 1 {
                switcher.selected_index = 0;
                switcher.animation.snap_positions_at(0.0, Instant::now());
                switcher.scroll_direction = direction;
                switcher.restart_stage();
                self.overlays.alt_tab_switcher = Some(switcher);
                return;
            }

            let selected_index = selected_window
                .and_then(|selected| {
                    switcher
                        .entries
                        .iter()
                        .position(|entry| entry.window == selected)
                })
                .unwrap_or(0);
            let next = selected_index as i64 + if backwards { -1 } else { 1 };
            switcher.selected_index = next.rem_euclid(switcher.entries.len() as i64) as usize;

            if entries_changed {
                switcher
                    .animation
                    .snap_positions_at(switcher.selected_index as f64, Instant::now());
            } else {
                let (target, wrapped) = step_target(
                    switcher.animation.scroll_target(),
                    direction,
                    switcher.entries.len(),
                );
                let rapid = switcher
                    .last_step
                    .is_some_and(|last| last.elapsed() < Duration::from_millis(150));
                switcher.last_step = Some(Instant::now());
                if wrapped {
                    switcher.animation.snap_positions_at(target, Instant::now());
                } else {
                    let (duration, easing) = if rapid {
                        (
                            Duration::from_millis(common::constants::KEY_REPEAT_INTERVAL_MS),
                            Easing::Linear,
                        )
                    } else {
                        (SWITCHER_SCROLL_DURATION, Easing::EaseOutCubic)
                    };
                    switcher.animation.retarget_positions_at(
                        target,
                        duration,
                        easing,
                        Instant::now(),
                    );
                }
            }
            switcher.scroll_direction = direction;
            switcher.restart_stage();
            self.overlays.alt_tab_switcher = Some(switcher);
            return;
        }

        if self.overlays.launcher.is_visible() {
            self.overlays.launcher.toggle();
        }

        self.cleanup_windows();
        let entries = self
            .windows
            .iter()
            .rev()
            .filter(|w| !is_window_exiting(w))
            .filter(|window| {
                !metadata::get(window).is_some_and(|metadata| metadata.is_always_on_top_kind())
            })
            .filter_map(|window| {
                let metadata = metadata::get(window)?;
                let process_id = window
                    .toplevel()
                    .and_then(|toplevel| {
                        self.wayland
                            .display_handle
                            .get_client(toplevel.wl_surface().id())
                            .ok()
                    })
                    .and_then(|client| client.get_credentials(&self.wayland.display_handle).ok())
                    .and_then(|credentials| u32::try_from(credentials.pid).ok())
                    .filter(|pid| *pid > 0);
                let icon_app_id = services::system::window::get_window_icon_id(
                    &metadata.app_id,
                    &metadata.title,
                    process_id,
                );
                let app_name = services::system::window::get_app_display_name_with_pid(
                    &metadata.app_id,
                    &metadata.title,
                    process_id,
                );
                let app_name = if app_name.is_empty() {
                    "Application".to_string()
                } else {
                    app_name
                };

                let icon_pixbuf =
                    std::panic::catch_unwind(|| ui_kit::get_app_icon_pixbuf_any(&icon_app_id, 32))
                        .inspect_err(|_| {
                            tracing::warn!("icon resolution panicked for '{icon_app_id}'");
                        })
                        .unwrap_or(None);

                Some(AltTabEntry {
                    window: window.clone(),
                    app_name,
                    icon_pixbuf,
                })
            })
            .collect::<Vec<_>>();

        if entries.is_empty() {
            return;
        }

        let selected_index = match (entries.len() == 1, backwards) {
            (true, _) => 0,
            (false, true) => entries.len() - 1,
            (false, false) => 1,
        };
        let selected = selected_index.min(entries.len() - 1);
        self.overlays.alt_tab_switcher = Some(AltTabSwitcher {
            entries,
            selected_index: selected,
            hovered: None,
            animation: SwitcherMotion::preview_at(selected as f64, Instant::now()),
            closing: false,
            last_step: None,
            held_direction: None,
            repeat_started: None,
            last_repeat: None,
            scroll_direction: if backwards { -1.0 } else { 1.0 },
        });
    }
}
