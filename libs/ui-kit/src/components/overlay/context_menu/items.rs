use crate::components::overlay::{max_popover_height, max_popover_width, popup_fit, EDGE_MARGIN};

use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Image, Label, Orientation, Popover, PositionType, Separator};

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use super::models::wire_row_hover;
use super::ContextMenu;

pub const MENU_ROW_SPACING: i32 = 8;

pub fn resolve_icon(name_or_path: &str, size: i32) -> Image {
    let img = if Path::new(name_or_path).exists() {
        Image::from_file(name_or_path)
    } else {
        Image::from_icon_name(name_or_path)
    };
    img.set_pixel_size(size);
    img.set_valign(Align::Center);
    img
}

fn capped_menu_scrolled(parent: &gtk4::Widget, vbox: &Box) -> gtk4::ScrolledWindow {
    let scrolled = gtk4::ScrolledWindow::new();
    scrolled.set_hscrollbar_policy(gtk4::PolicyType::Never);
    scrolled.set_vscrollbar_policy(gtk4::PolicyType::Automatic);
    scrolled.set_propagate_natural_width(true);
    scrolled.set_propagate_natural_height(true);
    if let Some(max_height) = max_popover_height(parent, EDGE_MARGIN) {
        scrolled.set_max_content_height(max_height);
    }
    if let Some(max_width) = max_popover_width(parent, EDGE_MARGIN) {
        scrolled.set_max_content_width(max_width);
    }
    scrolled.set_child(Some(vbox));
    scrolled
}

pub fn create_menu_popover(parent: &gtk4::Widget, x: f64, y: f64) -> (Popover, Box) {
    let popover = Popover::builder().has_arrow(false).autohide(true).build();
    popover.set_parent(parent);
    popover.add_css_class("context-menu-popover");
    popover.add_css_class("explore-popover");
    popover.add_css_class("desktop-context-menu");

    let rect = gtk4::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
    popover.set_pointing_to(Some(&rect));

    let vbox = create_menu_box(200);
    let scrolled = capped_menu_scrolled(parent, &vbox);
    popover.set_child(Some(&scrolled));
    (popover, vbox)
}

pub fn create_menu_for(parent: &gtk4::Widget, position: PositionType) -> (Popover, Box) {
    let popover = Popover::builder()
        .has_arrow(false)
        .autohide(true)
        .position(position)
        .build();
    popover.set_parent(parent);
    popover.add_css_class("context-menu-popover");
    popover.add_css_class("tray-context-menu");

    let vbox = create_menu_box(190);
    let scrolled = capped_menu_scrolled(parent, &vbox);
    popover.set_child(Some(&scrolled));
    (popover, vbox)
}

pub fn create_menu_box(width: i32) -> Box {
    let vbox = Box::new(Orientation::Vertical, 2);
    vbox.set_css_classes(&["context-menu-box"]);
    vbox.set_width_request(width);
    vbox
}

pub fn create_submenu_popover(parent: &impl IsA<gtk4::Widget>, extra_class: &str) -> Popover {
    let sub_popover = Popover::builder()
        .has_arrow(false)
        .autohide(false)
        .position(PositionType::Right)
        .build();
    sub_popover.set_parent(parent);
    sub_popover.add_css_class("context-menu-popover");
    if !extra_class.is_empty() {
        sub_popover.add_css_class(extra_class);
    }
    sub_popover
}

pub fn create_menu_item(label: &str, icon: &str) -> Button {
    create_menu_full(label, icon, None, false, true)
}

pub fn create_menu_item_gicon(label: &str, icon: &impl IsA<gtk4::gio::Icon>) -> Button {
    let img = gtk4::Image::from_gicon(icon);
    img.set_pixel_size(16);
    img.set_valign(Align::Center);

    let hbox = menu_row();
    hbox.append(&img);
    hbox.append(&menu_label(label));

    build_menu_button(hbox, false, true)
}

pub fn create_menu_item_resolved(label: &str, icon_name_or_path: &str) -> Button {
    let img = resolve_icon(icon_name_or_path, 16);

    let hbox = menu_row();
    hbox.append(&img);
    hbox.append(&menu_label(label));

    build_menu_button(hbox, false, true)
}

pub fn create_menu_sens(label: &str, icon: &str, sensitive: bool) -> Button {
    create_menu_full(label, icon, None, false, sensitive)
}

pub fn create_menu_shortcut(label: &str, icon: &str, shortcut: &str) -> Button {
    create_menu_full(label, icon, Some(shortcut), false, true)
}

pub fn create_danger_item(label: &str, icon: &str) -> Button {
    create_menu_full(label, icon, None, true, true)
}

pub fn create_danger_btn(label: &str, icon: &str, sensitive: bool) -> Button {
    create_menu_full(label, icon, None, true, sensitive)
}

pub fn create_menu_full(
    label: &str,
    icon: &str,
    shortcut: Option<&str>,
    is_destructive: bool,
    is_sensitive: bool,
) -> Button {
    let hbox = menu_row();
    if !icon.is_empty() {
        hbox.append(&resolve_icon(icon, 16));
    }
    hbox.append(&menu_label(label));

    if let Some(sc) = shortcut {
        hbox.append(&shortcut_label(sc));
    }

    build_menu_button(hbox, is_destructive, is_sensitive)
}

pub fn create_menu_text(
    label: &str,
    is_checked: bool,
    is_destructive: bool,
    is_sensitive: bool,
) -> Button {
    let hbox = menu_row();
    if is_checked {
        hbox.append(&resolve_icon("check", 14));
    }
    hbox.append(&menu_label(label));

    build_menu_button(hbox, is_destructive, is_sensitive)
}

pub fn create_submenu_item(label: &str, icon: Option<&str>, is_sensitive: bool) -> Button {
    let hbox = menu_row();
    if let Some(icon_name) = icon {
        hbox.append(&resolve_icon(icon_name, 16));
    }
    hbox.append(&menu_label(label));

    let arrow = resolve_icon("go-next-symbolic", 12);
    arrow.set_halign(Align::End);
    hbox.append(&arrow);

    build_menu_button(hbox, false, is_sensitive)
}

pub fn create_menu_sep() -> Separator {
    let sep = Separator::new(Orientation::Horizontal);
    sep.add_css_class("context-menu-separator");
    sep.add_css_class("menu-sep");
    sep
}

pub fn create_group_header(label: &str) -> Label {
    Label::builder()
        .label(label)
        .halign(Align::Start)
        .css_classes(vec![
            "context-menu-header".to_string(),
            "group-header-label".to_string(),
        ])
        .build()
}

pub fn create_footer_box() -> (Box, Box) {
    let footer_container = Box::new(Orientation::Horizontal, 0);
    footer_container.add_css_class("context-menu-footer");
    footer_container.set_halign(Align::Fill);

    let footer_box = Box::new(Orientation::Horizontal, 6);
    footer_box.set_halign(Align::Start);
    footer_box.set_homogeneous(false);

    footer_container.append(&footer_box);
    (footer_container, footer_box)
}

pub fn create_footer_btn(icon: &str, tooltip: &str) -> Button {
    let img = resolve_icon(icon, 14);

    let btn = Button::builder()
        .child(&img)
        .tooltip_text(tooltip)
        .css_classes(vec![
            "flat".to_string(),
            "context-menu-footer-btn".to_string(),
        ])
        .halign(Align::Center)
        .valign(Align::Center)
        .focusable(false)
        .build();

    btn.set_cursor_from_name(Some("pointer"));
    btn
}

pub fn menu_row() -> Box {
    let hbox = Box::new(Orientation::Horizontal, MENU_ROW_SPACING);
    hbox.set_halign(Align::Fill);
    hbox
}

pub fn menu_label(label: &str) -> Label {
    Label::builder()
        .label(label)
        .halign(Align::Start)
        .hexpand(true)
        .valign(Align::Center)
        .build()
}

pub fn shortcut_label(sc: &str) -> Label {
    Label::builder()
        .label(sc)
        .halign(Align::End)
        .valign(Align::Center)
        .css_classes(vec!["shortcut-label".to_string()])
        .build()
}

pub fn build_menu_button(hbox: Box, is_destructive: bool, is_sensitive: bool) -> Button {
    let mut css_classes = vec!["flat".to_string(), "context-menu-item".to_string()];
    if is_destructive {
        css_classes.push("destructive".to_string());
    }

    let btn = Button::builder()
        .child(&hbox)
        .css_classes(css_classes)
        .halign(Align::Fill)
        .focusable(false)
        .sensitive(is_sensitive)
        .build();

    btn.set_cursor_from_name(Some("pointer"));
    btn
}

impl ContextMenu {
    pub fn item(self, label: &str, icon: &str, on_click: impl Fn() + 'static) -> Self {
        self.append_item(create_menu_item(label, icon), on_click)
    }
    pub fn item_with_gicon(
        self,
        label: &str,
        icon: &impl IsA<gtk4::gio::Icon>,
        on_click: impl Fn() + 'static,
    ) -> Self {
        self.append_item(create_menu_item_gicon(label, icon), on_click)
    }
    pub fn item_with_icon_name(
        self,
        label: &str,
        icon_name_or_path: &str,
        on_click: impl Fn() + 'static,
    ) -> Self {
        self.append_item(
            create_menu_item_resolved(label, icon_name_or_path),
            on_click,
        )
    }
    pub fn item_sensitive(
        self,
        label: &str,
        icon: &str,
        sensitive: bool,
        on_click: impl Fn() + 'static,
    ) -> Self {
        self.append_item(create_menu_sens(label, icon, sensitive), on_click)
    }
    pub fn item_with_shortcut(
        self,
        label: &str,
        icon: &str,
        shortcut: &str,
        on_click: impl Fn() + 'static,
    ) -> Self {
        self.append_item(create_menu_shortcut(label, icon, shortcut), on_click)
    }
    pub fn destructive_item(self, label: &str, icon: &str, on_click: impl Fn() + 'static) -> Self {
        self.append_item(create_danger_item(label, icon), on_click)
    }
    pub fn danger_sensitive(
        self,
        label: &str,
        icon: &str,
        sensitive: bool,
        on_click: impl Fn() + 'static,
    ) -> Self {
        self.append_item(create_danger_btn(label, icon, sensitive), on_click)
    }
    pub fn separator(self) -> Self {
        self.vbox.append(&create_menu_sep());
        self
    }
    pub fn group_header(self, label: &str) -> Self {
        self.vbox.append(&create_group_header(label));
        self
    }
    pub fn submenu(
        self,
        label: &str,
        icon: Option<&str>,
        build_sub: impl FnOnce(ContextMenu) -> ContextMenu,
    ) -> Self {
        let btn = create_submenu_item(label, icon, true);
        let sub_popover = create_submenu_popover(&btn, "explore-popover");

        let mut all_ancestors = self.ancestor_popovers.clone();
        all_ancestors.push(self.popover.clone());

        let sub_builder = ContextMenu {
            popover: sub_popover.clone(),
            vbox: create_menu_box(180),
            footer_box: None,
            active_subpopover: Rc::new(RefCell::new(None)),
            ancestor_popovers: all_ancestors,
            pointer_point: None,
        };

        let sub_built = build_sub(sub_builder);
        let sub_scrolled = gtk4::ScrolledWindow::new();
        sub_scrolled.set_hscrollbar_policy(gtk4::PolicyType::Never);
        sub_scrolled.set_vscrollbar_policy(gtk4::PolicyType::Automatic);
        sub_scrolled.set_propagate_natural_width(true);
        sub_scrolled.set_propagate_natural_height(true);
        let anchor = btn.upcast_ref::<gtk4::Widget>();
        if let Some(max_height) = max_popover_height(anchor, EDGE_MARGIN) {
            sub_scrolled.set_max_content_height(max_height);
        }
        if let Some(max_width) = max_popover_width(anchor, EDGE_MARGIN) {
            sub_scrolled.set_max_content_width(max_width);
        }
        sub_scrolled.set_child(Some(&sub_built.vbox));
        sub_popover.set_child(Some(&sub_scrolled));

        let sub_pop_click = sub_popover.clone();
        btn.connect_clicked(move |_| {
            popup_fit(&sub_pop_click, sub_pop_click.position());
        });

        let sub_pop_hover = sub_popover.clone();
        let active_sub = self.active_subpopover.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            let mut cur = active_sub.borrow_mut();
            if let Some(prev) = cur.take() {
                if prev != sub_pop_hover {
                    prev.popdown();
                }
            }
            popup_fit(&sub_pop_hover, sub_pop_hover.position());
            *cur = Some(sub_pop_hover.clone());
        });
        btn.add_controller(motion);
        wire_row_hover(&btn);

        self.vbox.append(&btn);
        self
    }
    pub fn custom_items(self, build_fn: impl FnOnce(&Box, &Popover)) -> Self {
        build_fn(&self.vbox, &self.popover);
        self
    }
    pub fn custom_widget(self, widget: &impl IsA<gtk4::Widget>) -> Self {
        self.vbox.append(widget);
        self
    }
    pub fn raw_item(self, button: &Button) -> Self {
        self.vbox.append(button);
        self
    }
    pub fn footer_button(
        mut self,
        icon: &str,
        tooltip: &str,
        on_click: impl Fn() + 'static,
    ) -> Self {
        let footer_box = self.ensure_footer_box();
        let btn = create_footer_btn(icon, tooltip);
        self.wire_click(&btn, on_click);
        let active_sub = self.active_subpopover.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            if let Some(pop) = active_sub.borrow_mut().take() {
                pop.popdown();
            }
        });
        btn.add_controller(motion);
        footer_box.append(&btn);
        self
    }
    pub fn footer_sensitive(
        mut self,
        icon: &str,
        tooltip: &str,
        sensitive: bool,
        on_click: impl Fn() + 'static,
    ) -> Self {
        let footer_box = self.ensure_footer_box();
        let btn = create_footer_btn(icon, tooltip);
        btn.set_sensitive(sensitive);
        self.wire_click(&btn, on_click);
        let active_sub = self.active_subpopover.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            if let Some(pop) = active_sub.borrow_mut().take() {
                pop.popdown();
            }
        });
        btn.add_controller(motion);
        footer_box.append(&btn);
        self
    }
}
