use std::{process::Command, time::Instant};

use gtk4::{gio, prelude::*};
use smithay::utils::{Logical, Point};

use super::{
    resources, DesktopMenu, DesktopOverlay, MenuKind, DOUBLE_CLICK_INTERVAL, ICON_HEIGHT,
    ICON_WIDTH, MENU_PAD_Y, MENU_ROW_HEIGHT, MENU_WIDTH,
};

impl DesktopOverlay {
    /// Handles a desktop pointer press and returns whether it belongs to the desktop.
    pub(crate) fn pointer_button(&mut self, position: Point<f64, Logical>, button: u32) -> bool {
        if self.menu.is_some() {
            if button == common::BTN_LEFT {
                let menu = self.menu.take().expect("menu was checked above");
                let row = self.menu_row_at(position, menu.position, &menu.kind);
                if let Some(row) = row {
                    self.activate_menu_item(menu.kind, row);
                }
                self.dirty = true;
                return true;
            }
            if button == common::BTN_RIGHT {
                self.menu = None;
                self.dirty = true;
                return true;
            }
        }

        let entry_index = self.entry_at(position);
        match button {
            common::BTN_LEFT => {
                if let Some(index) = entry_index {
                    let now = Instant::now();
                    let double_click = self
                        .last_click
                        .map(|(previous, at)| {
                            previous == index && now.duration_since(at) <= DOUBLE_CLICK_INTERVAL
                        })
                        .unwrap_or(false);
                    self.dirty = true;
                    if double_click {
                        self.selected = Some(index);
                        self.last_click = None;
                        self.open_entry(index);
                    } else {
                        self.selected = if self.selected == Some(index) {
                            None
                        } else {
                            Some(index)
                        };
                        self.last_click = Some((index, now));
                    }
                } else {
                    self.selected = None;
                    self.last_click = None;
                    self.menu = None;
                    self.dirty = true;
                }
                true
            }
            common::BTN_RIGHT => {
                let kind = entry_index
                    .and_then(|index| self.entries.get(index))
                    .map(|entry| MenuKind::Entry {
                        path: entry.path.clone(),
                        is_dir: entry.is_dir,
                    })
                    .unwrap_or(MenuKind::Background);
                self.menu = Some(DesktopMenu { position, kind });
                self.dirty = true;
                true
            }
            _ => false,
        }
    }

    fn entry_at(&self, position: Point<f64, Logical>) -> Option<usize> {
        self.entries
            .iter()
            .enumerate()
            .find(|(index, entry)| {
                let (x, y) = self.entry_position(*index, entry);
                position.x >= x
                    && position.x <= x + ICON_WIDTH
                    && position.y >= y
                    && position.y <= y + ICON_HEIGHT
            })
            .map(|(index, _)| index)
    }

    fn menu_row_at(
        &self,
        position: Point<f64, Logical>,
        origin: Point<f64, Logical>,
        kind: &MenuKind,
    ) -> Option<usize> {
        let labels = Self::menu_labels(kind);
        let (x, y) = self.clamp_menu_position(origin, labels.len());
        let height = labels.len() as f64 * MENU_ROW_HEIGHT + MENU_PAD_Y * 2.0;
        if position.x < x
            || position.x > x + MENU_WIDTH
            || position.y < y
            || position.y > y + height
        {
            return None;
        }
        Some(((position.y - y - MENU_PAD_Y) / MENU_ROW_HEIGHT).floor() as usize)
            .filter(|index| *index < labels.len())
    }

    fn activate_menu_item(&mut self, kind: MenuKind, row: usize) {
        match kind {
            MenuKind::Entry { path, .. } => match row {
                0 => Self::open_target(&path),
                3 => {
                    if let Err(error) = gio::File::for_path(path).trash(None::<&gio::Cancellable>) {
                        tracing::warn!("cannot move desktop entry to trash: {error}");
                    }
                    self.refresh();
                }
                _ => {}
            },
            MenuKind::Background => match row {
                0 => {
                    let _ = std::fs::create_dir(resources::unique_desktop_path("New Folder", ""));
                    self.refresh();
                }
                1 => {
                    let _ =
                        std::fs::write(resources::unique_desktop_path("New Document", ".txt"), "");
                    self.refresh();
                }
                2 => {
                    services::config::desktop_layout::clear();
                    services::config::desktop_layout::flush_if_dirty();
                    self.dirty = true;
                }
                3 => self.pick_wallpaper(),
                4 => {
                    Self::open_terminal(&resources::desktop_dir());
                }
                _ => {}
            },
        }
    }

    fn open_entry(&self, index: usize) {
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        Self::open_path(&entry.path, entry.is_dir);
    }

    fn open_path(path: &std::path::Path, is_dir: bool) {
        if is_dir {
            if Self::open_terminal(path) {
                return;
            }
        }
        Self::open_target(path);
    }

    fn open_target(path: &std::path::Path) {
        if !services::filedialog::open::open_target(&path.to_string_lossy()) {
            tracing::warn!("cannot open desktop entry {}", path.display());
        }
    }

    fn open_terminal(directory: &std::path::Path) -> bool {
        Command::new("alacritty")
            .arg("--working-directory")
            .arg(directory)
            .spawn()
            .or_else(|_| {
                Command::new("foot")
                    .arg("--working-directory")
                    .arg(directory)
                    .spawn()
            })
            .is_ok()
    }

    fn pick_wallpaper(&self) {
        let sender = self.wallpaper_result_tx.clone();
        let spawned = threading::spawn_named("desktop-wallpaper-picker", move || {
            let Some(path) = resources::select_wallpaper() else {
                return;
            };
            let saved = services::wallpaper::set_wallpaper(&path).ok();
            let _ = sender.send(saved);
        });
        if let Err(error) = spawned {
            tracing::warn!("cannot start wallpaper picker: {error}");
        }
    }
}
