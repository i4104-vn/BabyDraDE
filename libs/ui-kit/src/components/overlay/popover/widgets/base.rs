use crate::components::overlay::context_menu::{attach_popover_motion, popdown_popover_animated};
use crate::components::overlay::popover::popup_fit;
use gtk4::prelude::*;
use gtk4::{Box, Button, Orientation, Popover, PositionType, Widget};
use std::ops::Deref;

pub fn create_popover_raw(
    parent: &impl IsA<Widget>,
    position: PositionType,
    css_class: &str,
) -> Popover {
    let popover = Popover::builder()
        .has_arrow(false)
        .autohide(true)
        .position(position)
        .build();
    popover.set_parent(parent.as_ref());
    popover.add_css_class("fluent-popover");
    if !css_class.is_empty() {
        for cls in css_class.split_whitespace() {
            popover.add_css_class(cls);
        }
    }
    popover
}

pub fn create_popover(
    parent: &impl IsA<Widget>,
    position: PositionType,
    css_class: &str,
) -> Popover {
    let popover = create_popover_raw(parent, position, css_class);
    attach_popover_motion(&popover);
    popover
}

pub struct FluentPopover {
    popover: Popover,
    container: Box,
}

impl Deref for FluentPopover {
    type Target = Popover;

    fn deref(&self) -> &Self::Target {
        &self.popover
    }
}

impl FluentPopover {
    pub fn new(parent: &impl IsA<Widget>, position: PositionType) -> Self {
        let popover = create_popover(parent, position, "");
        let container = Box::new(Orientation::Vertical, 4);
        popover.set_child(Some(&container));

        Self { popover, container }
    }

    pub fn with_css_class(
        parent: &impl IsA<Widget>,
        position: PositionType,
        css_class: &str,
    ) -> Self {
        let popover = create_popover(parent, position, css_class);
        let container = Box::new(Orientation::Vertical, 4);
        popover.set_child(Some(&container));

        Self { popover, container }
    }

    pub fn set_position(&self, position: PositionType) {
        self.popover.set_position(position);
    }

    pub fn add_css_class(&self, class: &str) {
        self.popover.add_css_class(class);
    }

    pub fn append<W: IsA<Widget>>(&self, widget: &W) {
        self.container.append(widget);
    }

    pub fn set_child<W: IsA<Widget>>(&self, child: Option<&W>) {
        self.popover.set_child(child);
    }

    pub fn add_item(&self, label: &str, on_click: impl Fn() + 'static) -> Button {
        let btn = Button::builder()
            .label(label)
            .css_classes(["fluent-btn"])
            .halign(gtk4::Align::Fill)
            .build();

        let pop = self.popover.clone();
        btn.connect_clicked(move |_| {
            popdown_popover_animated(&pop);
            on_click();
        });

        self.container.append(&btn);
        btn
    }

    pub fn popup(&self) {
        popup_fit(&self.popover, self.popover.position());
    }

    pub fn popdown(&self) {
        popdown_popover_animated(&self.popover);
    }

    pub fn widget(&self) -> &Popover {
        &self.popover
    }

    pub fn container(&self) -> &Box {
        &self.container
    }
}
