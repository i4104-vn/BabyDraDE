use crate::application::ports::DesktopPort;
use crate::domain::desktop::DesktopEntry;
use gtk4::prelude::*;
use gtk4::{Box, GestureClick, Label, Orientation};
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
