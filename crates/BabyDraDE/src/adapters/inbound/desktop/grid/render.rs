use crate::application::ports::DesktopPort;
use crate::domain::desktop::DesktopEntry;
use gtk4::prelude::*;
use gtk4::{Box, Fixed, GestureClick, Label, Orientation};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::icons::get_theme_or_svg_icon;
use ui_kit::overlay::context_menu::ContextMenu;

pub fn create_icon_widget(
    entry: &DesktopEntry,
    rebuild: Rc<dyn Fn()>,
    cursor: Option<&gtk4::gdk::Cursor>,
    desktop: Arc<dyn DesktopPort>,
) -> Box {
    let icon_box = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(4)
        .halign(gtk4::Align::Center)
        .valign(gtk4::Align::Center)
        .css_classes(["desktop-icon"])
        .build();

    if let Some(cursor) = cursor {
        icon_box.set_cursor(Some(cursor));
    }

    let icon_img = get_theme_or_svg_icon(entry.icon_name(), 48);
    icon_img.add_css_class("desktop-icon-image");
    icon_box.append(&icon_img);

    let label = Label::builder()
        .label(entry.name())
        .css_classes(["desktop-icon-label"])
        .max_width_chars(12)
        .ellipsize(gtk4::pango::EllipsizeMode::End)
        .build();
    icon_box.append(&label);

    let path_clone = entry.path().to_path_buf();
    let is_dir = entry.is_dir();
    let menu_slot: Rc<RefCell<Option<Rc<ContextMenu>>>> = Rc::new(RefCell::new(None));

    let click = GestureClick::new();
    click.set_button(0);

    let box_click = icon_box.clone();
    let path_for_menu = path_clone.clone();
    let desktop_for_click = desktop.clone();

    click.connect_pressed(move |gesture, n_press, _, _| {
        let btn = gesture.current_button();
        match true {
            _ if btn == 1 => match true {
                _ if n_press == 1 => {
                    if box_click.has_css_class("selected") {
                        box_click.remove_css_class("selected");
                    } else {
                        box_click.add_css_class("selected");
                    }
                }
                _ if n_press >= 2 => {
                    if is_dir {
                        let opened = desktop_for_click.open_terminal(&path_clone);
                        if !opened {
                            desktop_for_click.open_target(&path_clone);
                        }
                    } else {
                        desktop_for_click.open_target(&path_clone);
                    }
                }
                _ => {}
            },
            _ if btn == 3 => {
                let mut slot = menu_slot.borrow_mut();
                let menu = slot.get_or_insert_with(|| {
                    let path_open = path_for_menu.clone();
                    let path_trash = path_for_menu.clone();
                    let rebuild = rebuild.clone();
                    let desktop_open = desktop_for_click.clone();
                    let desktop_trash = desktop_for_click.clone();
                    Rc::new(
                        ContextMenu::new(&box_click)
                            .item("Open", "folder", move || {
                                desktop_open.open_target(&path_open);
                            })
                            .separator()
                            .item("Copy", "copy", || {})
                            .item("Cut", "cut", || {})
                            .destructive_item("Move to Trash", "trash", move || {
                                desktop_trash.move_to_trash(&path_trash);
                                rebuild();
                            })
                            .separator()
                            .item("Properties", "info", || {}),
                    )
                });
                menu.popup();
            }
            _ => {}
        }
    });

    icon_box.add_controller(click);
    icon_box
}

pub(super) fn create_desktop_context_menu(
    parent: &Fixed,
    parent_win: &gtk4::ApplicationWindow,
    x: f64,
    y: f64,
    rebuild: &Rc<dyn Fn()>,
    desktop: &Arc<dyn DesktopPort>,
) {
    let rebuild_folder = rebuild.clone();
    let rebuild_doc = rebuild.clone();
    let rebuild_sort = rebuild.clone();
    let win_c = parent_win.clone();
    let create_folder_desktop = desktop.clone();
    let create_document_desktop = desktop.clone();
    let sort_desktop = desktop.clone();
    let terminal_desktop = desktop.clone();
    let wallpaper_desktop = desktop.clone();

    let menu = ContextMenu::at_coords(parent, x, y)
        .item("New Folder", "folder-new", move || {
            create_folder_desktop.create_folder();
            rebuild_folder();
        })
        .item("New Document", "edit", move || {
            create_document_desktop.create_document();
            rebuild_doc();
        })
        .separator()
        .item("Sort By Name", "view-grid", move || {
            sort_desktop.clear_positions();
            rebuild_sort();
        })
        .item("Change Wallpaper...", "display", move || {
            open_wallpaper_picker(&win_c, wallpaper_desktop.clone());
        })
        .separator()
        .item("Open in Terminal", "terminal", move || {
            terminal_desktop.open_terminal_on_desktop();
        });

    menu.popup();
}

fn open_wallpaper_picker(parent_win: &gtk4::ApplicationWindow, desktop: Arc<dyn DesktopPort>) {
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
                    if desktop.set_wallpaper(&path).is_ok() {
                        win_c.queue_draw();
                    }
                }
            }
        }
    });

    dialog.show();
}
