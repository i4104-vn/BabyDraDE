use std::{
    cell::Cell,
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::TryRecvError,
    time::{Duration, Instant},
};

use gtk4::gdk_pixbuf::Pixbuf;

use super::{DesktopOverlay, ENTRY_REFRESH_INTERVAL};

const RELOAD_POLL_INTERVAL: Duration = Duration::from_millis(100);

thread_local! {
    static LAST_RELOAD_POLL: Cell<Option<Instant>> = const { Cell::new(None) };
}

impl DesktopOverlay {
    pub(super) fn refresh_if_needed(&mut self) {
        if config_reload_received() || self.last_refresh.elapsed() >= ENTRY_REFRESH_INTERVAL {
            self.refresh();
        }
    }

    pub(super) fn refresh(&mut self) {
        let entries = services::desktop::fetch_desktop_entries();
        let names = entries
            .iter()
            .map(|entry| entry.name.clone())
            .collect::<Vec<_>>();
        services::config::desktop_layout::cleanup_stale(&names);
        if entries != self.entries {
            self.entries = entries;
            self.icons = self
                .entries
                .iter()
                .map(|entry| ui_kit::get_icon_pixbuf_from_filesystem(&entry.icon_name, 48))
                .collect();
            if self
                .selected
                .is_some_and(|selected| selected >= self.entries.len())
            {
                self.selected = None;
            }
            self.dirty = true;
        }

        let wallpaper_path = services::desktop::get_wallpaper();
        if wallpaper_path != self.wallpaper_path || self.wallpaper.is_none() {
            self.wallpaper = load_wallpaper(wallpaper_path.as_deref());
            self.wallpaper_path = wallpaper_path;
            self.dirty = true;
        }
        self.last_refresh = Instant::now();
    }

    pub(super) fn poll_wallpaper_result(&mut self) {
        match self.wallpaper_result_rx.try_recv() {
            Ok(path) => {
                if path.is_some() {
                    self.wallpaper_path = path;
                    self.wallpaper = load_wallpaper(self.wallpaper_path.as_deref());
                    self.dirty = true;
                }
            }
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => {}
        }
    }
}

fn config_reload_received() -> bool {
    let should_poll = LAST_RELOAD_POLL.with(|last_poll| {
        if last_poll
            .get()
            .is_some_and(|last| last.elapsed() < RELOAD_POLL_INTERVAL)
        {
            return false;
        }

        last_poll.set(Some(Instant::now()));
        true
    });

    should_poll && crate::modules::shell::desktop::bridge::take_reload()
}

fn load_wallpaper(path: Option<&Path>) -> Option<Pixbuf> {
    if let Some(path) = path {
        if let Ok(pixbuf) = Pixbuf::from_file(path) {
            return Some(pixbuf);
        }
    }
    Pixbuf::from_read(Cursor::new(
        services::desktop::get_default_wallpaper_bytes().to_vec(),
    ))
    .ok()
}

pub(super) fn desktop_dir() -> PathBuf {
    let path = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("Desktop");
    let _ = std::fs::create_dir_all(&path);
    path
}

pub(super) fn unique_desktop_path(stem: &str, suffix: &str) -> PathBuf {
    let directory = desktop_dir();
    let mut target = directory.join(format!("{stem}{suffix}"));
    let mut counter = 1;
    while target.exists() {
        counter += 1;
        target = directory.join(format!("{stem} ({counter}){suffix}"));
    }
    target
}

pub(super) fn select_wallpaper() -> Option<PathBuf> {
    let zenity = Command::new("zenity")
        .args([
            "--file-selection",
            "--title=Select Wallpaper",
            "--file-filter=Images | *.png *.jpg *.jpeg *.webp *.svg",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            (!path.is_empty()).then(|| PathBuf::from(path))
        });
    zenity.or_else(|| {
        Command::new("kdialog")
            .args([
                "--getopenfilename",
                "",
                "Images (*.png *.jpg *.jpeg *.webp *.svg)",
            ])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
                (!path.is_empty()).then(|| PathBuf::from(path))
            })
    })
}
