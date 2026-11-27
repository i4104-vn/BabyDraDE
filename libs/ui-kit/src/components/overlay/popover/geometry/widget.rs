use gtk4::prelude::*;
use gtk4::{Orientation, Popover, Widget};

use super::ScreenRect;

/// Returns the GDK monitor rectangle containing `widget`, in toplevel-relative
/// coordinates `(0, 0, width, height)`.
///
/// GDK4 does not expose a workarea API; the monitor geometry is the conservative
/// bound available to toolkit clients (shells reserve space via exclusive
/// zones). Popups are positioned in the toplevel's coordinate space, which for
/// full-screen / edge-anchored layer surfaces coincides with the monitor up to
/// the panel margin; the edge margin absorbs that small difference.
///
/// On Wayland layer-shell surfaces `monitor_at_surface()` can return `None`
/// before the surface enters an output or on compositors that omit it; fall
/// back to the primary monitor or the toplevel's own allocation so popups still
/// clamp and flip instead of overflowing off-screen.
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

/// Returns the origin of `widget` in its toplevel's coordinate space.
pub(super) fn widget_origin(widget: &Widget) -> (i32, i32) {
    let (x, y) = widget
        .root()
        .and_then(|root| widget.translate_coordinates(&root, 0.0, 0.0))
        .unwrap_or((0.0, 0.0));
    (x.round() as i32, y.round() as i32)
}

/// Returns the allocated bounds of `widget` in its toplevel's coordinate space.
pub fn widget_rect(widget: &Widget) -> ScreenRect {
    let (x, y) = widget_origin(widget);
    ScreenRect::new(x, y, widget.width(), widget.height())
}

/// Largest popover width that fits on `widget`'s monitor with `margin` on both
/// sides. Returns `None` when no display is available.
pub fn max_popover_width(widget: &Widget, margin: i32) -> Option<i32> {
    let inset = margin.max(0).saturating_mul(2);
    monitor_rect_for(widget).map(|rect| rect.width.saturating_sub(inset).max(1))
}

/// Largest popover height that fits on `widget`'s monitor with `margin` on both
/// sides. Returns `None` when no display is available.
pub fn max_popover_height(widget: &Widget, margin: i32) -> Option<i32> {
    let inset = margin.max(0).saturating_mul(2);
    monitor_rect_for(widget).map(|rect| rect.height.saturating_sub(inset).max(1))
}

/// Measures the natural size of a popover's content.
pub(super) fn popover_size(popover: &Popover) -> (i32, i32) {
    let (min_width, natural_width, _, _) = popover.measure(Orientation::Horizontal, -1);
    let (min_height, natural_height, _, _) = popover.measure(Orientation::Vertical, natural_width);
    (natural_width.max(min_width), natural_height.max(min_height))
}
