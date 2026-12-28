use super::models::{notify_visibility, wire_row_hover, OPEN_MENUS};
use super::motion::{attach_open_animation, popdown_popover_animated};
use super::*;
use crate::components::overlay::{max_popover_height, max_popover_width, popup_fit, EDGE_MARGIN};

impl ContextMenu {
    pub fn new(parent: &impl IsA<gtk4::Widget>) -> Self {
        let popover = Popover::builder()
            .has_arrow(false)
            .autohide(true)
            .position(PositionType::Bottom)
            .halign(gtk4::Align::Start)
            .build();
        popover.set_offset(0, 8);
        popover.set_parent(parent.as_ref());
        popover.add_css_class("context-menu-popover");
        popover.add_css_class("explore-popover");
        popover.add_css_class("desktop-context-menu");

        let vbox = create_menu_box(200);
        let scrolled = gtk4::ScrolledWindow::new();
        scrolled.set_hscrollbar_policy(gtk4::PolicyType::Never);
        scrolled.set_vscrollbar_policy(gtk4::PolicyType::Automatic);
        scrolled.set_propagate_natural_width(true);
        scrolled.set_propagate_natural_height(true);
        if let Some(max_height) = max_popover_height(parent.as_ref(), EDGE_MARGIN) {
            scrolled.set_max_content_height(max_height);
        }
        if let Some(max_width) = max_popover_width(parent.as_ref(), EDGE_MARGIN) {
            scrolled.set_max_content_width(max_width);
        }
        scrolled.set_child(Some(&vbox));
        popover.set_child(Some(&crate::components::wrap_with_spotlight(
            &scrolled, 16.0,
        )));
        attach_open_animation(&popover, &vbox);

        let active_subpopover: Rc<RefCell<Option<Popover>>> = Rc::new(RefCell::new(None));
        let active_sub_close = active_subpopover.clone();
        let closed_popover = popover.clone();
        popover.connect_closed(move |_| {
            if let Some(sub) = active_sub_close.borrow_mut().take() {
                popdown_popover_animated(&sub);
            }
            OPEN_MENUS.with(|menus| {
                menus.borrow_mut().retain(|menu| menu != &closed_popover);
            });
            notify_visibility(false);
        });

        let escape = gtk4::EventControllerKey::new();
        let escape_popover = popover.clone();
        escape.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape && escape_popover.is_visible() {
                popdown_popover_animated(&escape_popover);
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        popover.add_controller(escape);

        OPEN_MENUS.with(|menus| menus.borrow_mut().push(popover.clone()));

        Self {
            popover,
            vbox,
            footer_box: None,
            active_subpopover,
            ancestor_popovers: Vec::new(),
            pointer_point: None,
        }
    }
    pub fn at_coords(parent: &impl IsA<gtk4::Widget>, x: f64, y: f64) -> Self {
        let mut menu = Self::new(parent);
        menu.popover.set_has_arrow(false);
        menu.pointer_point = Some((x, y));
        let rect = gtk4::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
        menu.popover.set_pointing_to(Some(&rect));
        menu
    }
    pub fn relative_to(parent: &impl IsA<gtk4::Widget>, pos: PositionType) -> Self {
        let menu = Self::new(parent);
        menu.popover.set_has_arrow(true);
        menu.popover.set_position(pos);
        menu
    }
    pub fn with_width(self, width: i32) -> Self {
        self.vbox.set_width_request(width);
        self
    }
    pub fn with_css_class(self, class: &str) -> Self {
        self.popover.add_css_class(class);
        self
    }
    pub fn with_position(self, position: PositionType) -> Self {
        self.popover.set_position(position);
        self
    }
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
        sub_popover.set_child(Some(&crate::components::wrap_with_spotlight(
            &sub_scrolled,
            16.0,
        )));
        attach_open_animation(&sub_popover, &sub_built.vbox);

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
                    popdown_popover_animated(&prev);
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
                popdown_popover_animated(&pop);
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
                popdown_popover_animated(&pop);
            }
        });
        btn.add_controller(motion);
        footer_box.append(&btn);
        self
    }
}
