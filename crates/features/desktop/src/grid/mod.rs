pub mod render;

use gtk4::prelude::*;
use gtk4::{Fixed, GestureClick};
use services::desktop::fetch_desktop_entries;
use ui_kit::overlay::context_menu::ContextMenu;

use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

type RebuildCallback = Rc<dyn Fn()>;
type RebuildHolder = Rc<std::cell::RefCell<Option<RebuildCallback>>>;

struct DesktopMenuContext {
    parent: Fixed,
    parent_win: gtk4::ApplicationWindow,
    x: f64,
    y: f64,
    rebuild: RebuildCallback,
}

/// Builds the icon grid and wires rebuild, resize, and context-menu callbacks.
pub fn create_desktop_grid(parent_window: &gtk4::ApplicationWindow) -> (Fixed, Rc<dyn Fn()>) {
    let fixed = Fixed::new();
    fixed.set_hexpand(true);
    fixed.set_vexpand(true);
    fixed.add_css_class("desktop-grid");

    let fixed_rebuild = fixed.clone();
    let parent_win_c = parent_window.clone();

    let rebuild_holder: RebuildHolder = Rc::new(std::cell::RefCell::new(None));
    let holder_c = rebuild_holder.clone();

    let rebuild_fn: Rc<dyn Fn()> = Rc::new(move || {
        while let Some(child) = fixed_rebuild.first_child() {
            fixed_rebuild.remove(&child);
        }

        let entries = fetch_desktop_entries();
        let win_h = parent_win_c.height().max(600);

        let icon_w = 90.0;
        let icon_h = 100.0;
        let pad_x = 16.0;
        let pad_y = 48.0;

        let max_rows = ((win_h as f64 - pad_y - 20.0) / icon_h).max(1.0) as usize;

        let names: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
        services::config::desktop_layout::cleanup_stale(&names);

        for (idx, entry) in entries.iter().enumerate() {
            let (x, y) =
                if let Some(pos) = services::config::desktop_layout::get_position(&entry.name) {
                    (pos.0 as f64, pos.1 as f64)
                } else {
                    let col = idx / max_rows;
                    let row = idx % max_rows;
                    (
                        pad_x + (col as f64) * (icon_w + 12.0),
                        pad_y + (row as f64) * icon_h,
                    )
                };

            let holder_icon = holder_c.clone();
            let rebuild_self: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(ref f) = *holder_icon.borrow() {
                    f();
                }
            });

            let icon_widget = render::create_icon_widget(entry, rebuild_self);
            fixed_rebuild.put(&icon_widget, x, y);
        }
    });

    *rebuild_holder.borrow_mut() = Some(rebuild_fn.clone());

    let initial_rebuild = rebuild_fn.clone();
    glib::idle_add_local_once(move || {
        initial_rebuild();
    });

    let rebuild_resize = rebuild_fn.clone();
    parent_window.connect_notify_local(Some("default-height"), move |_, _| {
        rebuild_resize();
    });

    let bg_click = GestureClick::new();
    bg_click.set_button(0);

    let fixed_click = fixed.clone();
    let win_for_menu = parent_window.clone();
    let rebuild_for_menu = rebuild_fn.clone();

    bg_click.connect_pressed(move |g, _, x, y| {
        let btn = g.current_button();
        match true {
            _ if btn == 1 => {
                let mut child = fixed_click.first_child();
                while let Some(w) = child {
                    w.remove_css_class("selected");
                    child = w.next_sibling();
                }
            }
            _ if btn == 3 => {
                show_desktop_context_menu(&DesktopMenuContext {
                    parent: fixed_click.clone(),
                    parent_win: win_for_menu.clone(),
                    x,
                    y,
                    rebuild: rebuild_for_menu.clone(),
                });
            }
            _ => {}
        }
    });
    fixed.add_controller(bg_click);

    (fixed, rebuild_fn)
}

/// Opens the desktop context menu with actions for files, sorting, and wallpaper.
fn show_desktop_context_menu(ctx: &DesktopMenuContext) {
    let rebuild_folder = ctx.rebuild.clone();
    let rebuild_doc = ctx.rebuild.clone();
    let rebuild_sort = ctx.rebuild.clone();
    let win_c = ctx.parent_win.clone();

    let menu = ContextMenu::at_coords(&ctx.parent, ctx.x, ctx.y)
        .item("New Folder", "folder-new", move || {
            create_desktop_folder();
            rebuild_folder();
        })
        .item("New Document", "edit", move || {
            create_desktop_document();
            rebuild_doc();
        })
        .separator()
        .item("Sort By Name", "view-grid", move || {
            services::config::desktop_layout::clear();
            services::config::desktop_layout::flush_if_dirty();
            rebuild_sort();
        })
        .item("Change Wallpaper...", "display", move || {
            open_wallpaper_picker(&win_c);
        })
        .separator()
        .item("Open in Terminal", "terminal", || {
            open_terminal_in_desktop();
        });

    menu.popup();
}

fn get_desktop_dir() -> PathBuf {
    let desktop_dir = std::env::var("HOME")
        .map(|h| PathBuf::from(h).join("Desktop"))
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&desktop_dir);
    desktop_dir
}

fn unique_desktop_path(stem: &str, suffix: &str) -> PathBuf {
    let desktop = get_desktop_dir();
    let mut target = desktop.join(format!("{stem}{suffix}"));
    let mut counter = 1;
    while target.exists() {
        counter += 1;
        target = desktop.join(format!("{stem} ({counter}){suffix}"));
    }
    target
}

/// Creates a uniquely named folder on the desktop.
fn create_desktop_folder() {
    let _ = std::fs::create_dir(unique_desktop_path("New Folder", ""));
}

/// Creates a uniquely named empty text document on the desktop.
fn create_desktop_document() {
    let _ = std::fs::write(unique_desktop_path("New Document", ".txt"), "");
}

/// Opens a terminal in the desktop directory, trying Alacritty then Foot.
fn open_terminal_in_desktop() {
    let desktop = get_desktop_dir();
    let _ = Command::new("alacritty")
        .arg("--working-directory")
        .arg(&desktop)
        .spawn()
        .or_else(|_| {
            Command::new("foot")
                .arg("--working-directory")
                .arg(&desktop)
                .spawn()
        });
}

/// Shows an image file chooser and applies the selected wallpaper.
fn open_wallpaper_picker(parent_win: &gtk4::ApplicationWindow) {
    let dialog = gtk4::FileChooserNative::new(
        Some("Select Wallpaper"),
        Some(parent_win),
        gtk4::FileChooserAction::Open,
        Some("Select"),
        Some("Cancel"),
    );

    let filter = gtk4::FileFilter::new();
    filter.set_name(Some("Image Files (*.png, *.jpg, *.jpeg, *.svg, *.webp)"));
    filter.add_mime_type("image/png");
    filter.add_mime_type("image/jpeg");
    filter.add_mime_type("image/svg+xml");
    filter.add_mime_type("image/webp");
    dialog.add_filter(&filter);

    let win_c = parent_win.clone();
    dialog.connect_response(move |d, response| {
        if response == gtk4::ResponseType::Accept {
            if let Some(file) = d.file() {
                if let Some(path) = file.path() {
                    if let Ok(_dest) = services::wallpaper::set_wallpaper(&path) {
                        win_c.queue_draw();
                    }
                }
            }
        }
    });

    dialog.show();
}
