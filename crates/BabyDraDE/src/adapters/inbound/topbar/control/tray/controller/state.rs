use super::super::widgets::{ime, render, temperature};
use crate::adapters::inbound::topbar::control::layout::active_window_changed;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use crate::domain::topbar::TrayItem;
use common::enums::TraySyncMode;
use gtk4::glib;
use gtk4::prelude::*;
use render::build_tray_container;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui_kit::overlay::context_menu;

#[derive(Clone)]
pub(in crate::adapters::inbound::topbar::control) struct TrayController {
    pub(super) widget: gtk4::Box,
    pub(super) window: gtk4::ApplicationWindow,
    pub(super) snapshot: Rc<RefCell<Vec<TrayItem>>>,
    pub(super) buttons: Rc<RefCell<Vec<gtk4::Button>>>,
    pub(super) icon_widths: Rc<RefCell<Vec<i32>>>,
    pub(super) temperature: gtk4::Button,
    pub(super) ime: gtk4::Button,
    pub(super) item_count: Rc<Cell<usize>>,
    pub(super) icon_width: Rc<Cell<i32>>,
    pub(super) temperature_width: Rc<Cell<i32>>,
    pub(super) ime_width: Rc<Cell<i32>>,
    pub(super) compact_width: Rc<Cell<i32>>,
    pub(super) full_width: Rc<Cell<i32>>,
    pub(super) target_width: Rc<Cell<i32>>,
    pub(super) visible_count: Rc<Cell<usize>>,
    pub(super) generation: Rc<Cell<u64>>,
    pub(super) reader: Arc<dyn TopbarReadPort>,
    pub(super) commands: Arc<dyn TopbarCommandPort>,
    pub(super) last_active_window: Rc<RefCell<Option<(String, String)>>>,
}

impl TrayController {
    pub(in crate::adapters::inbound::topbar::control) fn new(
        window: &gtk4::ApplicationWindow,
        preload: &TopbarPreload,
        initial_items: &[TrayItem],
        reader: Arc<dyn TopbarReadPort>,
        commands: Arc<dyn TopbarCommandPort>,
    ) -> Self {
        let widget = build_tray_container();
        let temperature = temperature::create_temperature_widget(
            preload.tray_cpu_temp,
            &preload.tray_temps,
            reader.clone(),
        );
        let ime = ime::create_ime_widget(commands.clone());
        widget.append(&ime);
        widget.append(&temperature);
        let controller = Self {
            widget,
            window: window.clone(),
            snapshot: Rc::new(RefCell::new(Vec::new())),
            buttons: Rc::new(RefCell::new(Vec::new())),
            icon_widths: Rc::new(RefCell::new(Vec::new())),
            temperature,
            ime,
            item_count: Rc::new(Cell::new(0)),
            icon_width: Rc::new(Cell::new(0)),
            temperature_width: Rc::new(Cell::new(0)),
            ime_width: Rc::new(Cell::new(0)),
            compact_width: Rc::new(Cell::new(0)),
            full_width: Rc::new(Cell::new(0)),
            target_width: Rc::new(Cell::new(0)),
            visible_count: Rc::new(Cell::new(0)),
            generation: Rc::new(Cell::new(0)),
            reader: reader.clone(),
            commands: commands.clone(),
            last_active_window: Rc::new(RefCell::new(None)),
        };
        controller.sync_items(initial_items, TraySyncMode::Initial);
        let compact = controller.compact_width();
        controller.target_width.set(compact);
        let refresh = controller.clone();
        glib::timeout_add_local(Duration::from_millis(500), move || {
            let changed =
                active_window_changed(&refresh.last_active_window, refresh.reader.as_ref());
            if context_menu::any_open() && changed {
                context_menu::dismiss_all();
            }
            let items = refresh.reader.tray_items();
            if *refresh.snapshot.borrow() != items {
                refresh.sync_items(&items, TraySyncMode::Live);
            }
            glib::ControlFlow::Continue
        });
        controller
    }
    pub(in crate::adapters::inbound::topbar::control) fn widget(&self) -> &gtk4::Box {
        &self.widget
    }
    pub(in crate::adapters::inbound::topbar::control) fn icon_count(&self) -> usize {
        self.item_count.get()
    }
    pub(in crate::adapters::inbound::topbar::control) fn compact_width(&self) -> i32 {
        self.compact_width.get()
    }
    pub(in crate::adapters::inbound::topbar::control) fn full_width(&self) -> i32 {
        self.full_width.get()
    }
}
