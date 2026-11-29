use gtk4::prelude::*;
use gtk4::{Orientation, Popover, Widget};

use super::ScreenRect;

pub fn monitor_rect_for(widget: &Widget) -> Option<ScreenRect> {
    let root = widget.root()?;
    let display = gtk4::prelude::WidgetExt::display(&root);

    let monitor = root
        .surface()
        .and_then(|surface| display.monitor_at_surface(&surface))
        .or_else(|| {
            display
                .monitors()
                .item(0)
                .and_then(|obj| obj.downcast::<gtk4::gdk::Monitor>().ok())
        });

    if let Some(monitor) = monitor {
        let geom = monitor.geometry();
        return Some(ScreenRect::new(0, 0, geom.width(), geom.height()));
    }

    let (w, h) = (root.width(), root.height());
    if w > 0 && h > 0 {
        Some(ScreenRect::new(0, 0, w, h))
    } else {
        None
    }
}

pub(super) fn widget_origin(widget: &Widget) -> (i32, i32) {
    let (x, y) = widget
        .root()
        .and_then(|root| widget.translate_coordinates(&root, 0.0, 0.0))
        .unwrap_or((0.0, 0.0));
    (x.round() as i32, y.round() as i32)
}

pub fn widget_rect(widget: &Widget) -> ScreenRect {
    let (x, y) = widget_origin(widget);
    ScreenRect::new(x, y, widget.width(), widget.height())
}

pub fn max_popover_width(widget: &Widget, margin: i32) -> Option<i32> {
    let inset = margin.max(0).saturating_mul(2);
    monitor_rect_for(widget).map(|rect| rect.width.saturating_sub(inset).max(1))
}

pub fn max_popover_height(widget: &Widget, margin: i32) -> Option<i32> {
    let inset = margin.max(0).saturating_mul(2);
    monitor_rect_for(widget).map(|rect| rect.height.saturating_sub(inset).max(1))
}

pub(super) fn popover_size(popover: &Popover) -> (i32, i32) {
    let (min_width, natural_width, _, _) = popover.measure(Orientation::Horizontal, -1);
    let (min_height, natural_height, _, _) = popover.measure(Orientation::Vertical, natural_width);
    (natural_width.max(min_width), natural_height.max(min_height))
}
