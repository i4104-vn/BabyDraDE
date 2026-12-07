use gtk4::gio;
use gtk4::prelude::*;
use gtk4::{Box, GestureClick, Label, Orientation};
use services::desktop::DesktopEntry;
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;
use ui_kit::icons::get_theme_or_svg_icon;
use ui_kit::overlay::context_menu::ContextMenu;

pub fn create_icon_widget(
    entry: &DesktopEntry,
    rebuild: Rc<dyn Fn()>,
    cursor: Option<&gtk4::gdk::Cursor>,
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

    let icon_img = get_theme_or_svg_icon(&entry.icon_name, 48);
    icon_img.add_css_class("desktop-icon-image");
    icon_box.append(&icon_img);

    let label = Label::builder()
        .label(&entry.name)
        .css_classes(["desktop-icon-label"])
        .max_width_chars(12)
        .ellipsize(gtk4::pango::EllipsizeMode::End)
        .build();
    icon_box.append(&label);

    let path_clone = entry.path.clone();
    let is_dir = entry.is_dir;
    let menu_slot: Rc<RefCell<Option<Rc<ContextMenu>>>> = Rc::new(RefCell::new(None));

    let click = GestureClick::new();
    click.set_button(0);

    let box_click = icon_box.clone();
    let path_for_menu = path_clone.clone();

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
                        let opened = Command::new("alacritty")
                            .arg("--working-directory")
                            .arg(&path_clone)
                            .spawn()
                            .or_else(|_| {
                                Command::new("foot")
                                    .arg("--working-directory")
                                    .arg(&path_clone)
                                    .spawn()
                            })
                            .is_ok();
                        if !opened {
                            let _ = services::filedialog::open::open_target(
                                &path_clone.to_string_lossy(),
                            );
                        }
                    } else {
                        let _ =
                            services::filedialog::open::open_target(&path_clone.to_string_lossy());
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
                    Rc::new(
                        ContextMenu::new(&box_click)
                            .item("Open", "folder", move || {
                                let _ = services::filedialog::open::open_target(
                                    &path_open.to_string_lossy(),
                                );
                            })
                            .separator()
                            .item("Copy", "copy", || {})
                            .item("Cut", "cut", || {})
                            .destructive_item("Move to Trash", "trash", move || {
                                let f = gio::File::for_path(&path_trash);
                                let _ = f.trash(None::<&gio::Cancellable>);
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
