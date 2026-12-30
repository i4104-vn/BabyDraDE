use super::render::{self, create_desktop_context_menu};
use crate::adapters::inbound::preload;
use crate::application::ports::DesktopPort;
use crate::domain::desktop::grid;
use crate::domain::desktop::DesktopEntry;
use gtk4::prelude::*;
use gtk4::{Fixed, GestureClick};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

type RebuildCallback = Rc<dyn Fn()>;
type RebuildHolder = Rc<RefCell<Option<RebuildCallback>>>;

#[derive(Clone)]
pub struct DesktopGrid {
    apply: Rc<dyn Fn(Vec<DesktopEntry>)>,
}

impl DesktopGrid {
    pub fn apply_entries(&self, entries: Vec<DesktopEntry>) {
        (self.apply)(entries);
    }
}

pub fn create_desktop_grid(
    parent_window: &gtk4::ApplicationWindow,
    desktop: Arc<dyn DesktopPort>,
) -> (Fixed, DesktopGrid) {
    let fixed = Fixed::new();
    fixed.set_hexpand(true);
    fixed.set_vexpand(true);
    fixed.add_css_class("desktop-grid");

    let entries: Rc<RefCell<Vec<DesktopEntry>>> = Rc::new(RefCell::new(Vec::new()));
    let loaded = Rc::new(Cell::new(false));
    let last_max_rows = Rc::new(Cell::new(0_usize));
    let rebuild_holder: RebuildHolder = Rc::new(RefCell::new(None));

    let compute_max_rows = {
        let parent_win_c = parent_window.clone();
        move || grid::max_rows(parent_win_c.height())
    };

    let render_entries: Rc<dyn Fn()> = {
        let fixed_rebuild = fixed.clone();
        let entries = entries.clone();
        let holder_c = rebuild_holder.clone();
        let last_max_rows = last_max_rows.clone();
        let compute_max_rows = compute_max_rows.clone();
        let desktop = desktop.clone();

        Rc::new(move || {
            while let Some(child) = fixed_rebuild.first_child() {
                fixed_rebuild.remove(&child);
            }

            let max_rows = compute_max_rows();
            last_max_rows.set(max_rows);

            let entries = entries.borrow();
            let names: Vec<String> = entries
                .iter()
                .map(|entry| entry.name().to_string())
                .collect();
            desktop.cleanup_stale(&names);
            let positions = desktop.positions();
            let pointer_cursor = gtk4::gdk::Cursor::from_name("pointer", None);

            let rebuild_shared: Rc<dyn Fn()> = {
                let holder_icon = holder_c.clone();
                Rc::new(move || {
                    if let Some(ref f) = *holder_icon.borrow() {
                        f();
                    }
                })
            };

            for (idx, entry) in entries.iter().enumerate() {
                let (x, y) = if let Some(pos) = positions.get(entry.name()) {
                    (f64::from(pos.0), f64::from(pos.1))
                } else {
                    grid::default_position(idx, max_rows)
                };

                let icon_widget = render::create_icon_widget(
                    entry,
                    rebuild_shared.clone(),
                    pointer_cursor.as_ref(),
                    desktop.clone(),
                );
                fixed_rebuild.put(&icon_widget, x, y);
            }
        })
    };

    let apply_entries: Rc<dyn Fn(Vec<DesktopEntry>)> = {
        let loaded = loaded.clone();
        let render = render_entries.clone();
        Rc::new(move |new_entries| {
            *entries.borrow_mut() = new_entries;
            loaded.set(true);
            render();
        })
    };

    let rebuild_from_disk: Rc<dyn Fn()> = {
        let apply = apply_entries.clone();
        let desktop = desktop.clone();
        Rc::new(move || {
            let apply = apply.clone();
            let desktop = desktop.clone();
            preload::spawn_preload(
                "babydra-desktop-grid-reload",
                move || desktop.entries(),
                move |new_entries| apply(new_entries),
            );
        })
    };
    *rebuild_holder.borrow_mut() = Some(rebuild_from_disk.clone());

    let rebuild_resize = render_entries;
    parent_window.connect_notify_local(Some("default-height"), move |_, _| {
        if !loaded.get() {
            return;
        }
        let max_rows = compute_max_rows();
        if max_rows != last_max_rows.get() {
            rebuild_resize();
        }
    });

    let bg_click = GestureClick::new();
    bg_click.set_button(0);

    let fixed_click = fixed.clone();
    let win_for_menu = parent_window.clone();
    let rebuild_for_menu = rebuild_from_disk.clone();
    let desktop_for_menu = desktop.clone();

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
                create_desktop_context_menu(
                    &fixed_click,
                    &win_for_menu,
                    x,
                    y,
                    &rebuild_for_menu,
                    &desktop_for_menu,
                );
            }
            _ => {}
        }
    });
    fixed.add_controller(bg_click);

    (
        fixed,
        DesktopGrid {
            apply: apply_entries,
        },
    )
}
