use gtk4::gdk::Rectangle as GdkRectangle;
use gtk4::PositionType;

/// Default space kept between a popover and each monitor edge.
pub const EDGE_MARGIN: i32 = 8;
/// Gap between an anchor and the popover it opens (12px keeps tooltips and
/// menus clear of the icon row while staying compact).
pub const ANCHOR_GAP: i32 = 12;

/// Which end of the anchor's cross axis a popover is aligned to.
///
/// A bottom/top popover uses the horizontal axis as its cross axis, while a
/// left/right popover uses the vertical axis. `Start` keeps the popover's
/// leading edge on the anchor's leading edge; `End` keeps the trailing edges
/// together (useful for popovers that should grow upwards or leftwards).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrossAlign {
    #[default]
    Start,
    End,
}

/// How `fit_rect` reacts when the requested side has insufficient room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitPolicy {
    /// Try the opposite side when the preferred side lacks room. Used by
    /// generic dialogs/menus where flipping is the only way to stay visible.
    #[default]
    Flip,
    /// Stay on the preferred side; clamp and shrink instead of flipping.
    /// Used for topbar/status anchors so a popover never covers its icon.
    KeepSide,
}

/// A simple axis-aligned rectangle in screen/toplevel coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScreenRect {
    /// Creates a rectangle from its origin and size.
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Converts a GDK rectangle into a `ScreenRect`.
    pub fn from_gdk(rect: GdkRectangle) -> Self {
        Self::new(rect.x(), rect.y(), rect.width(), rect.height())
    }

    /// Right edge, saturating at the integer limit for empty/odd rectangles.
    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.width.max(0))
    }

    /// Bottom edge, saturating at the integer limit for empty/odd rectangles.
    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.height.max(0))
    }

    /// Returns a rectangle shifted inwards by `amount` on every side.
    pub fn inset(&self, amount: i32) -> Self {
        let amount = amount.max(0);
        let twice = amount.saturating_mul(2);
        Self::new(
            self.x.saturating_add(amount),
            self.y.saturating_add(amount),
            self.width.saturating_sub(twice).max(0),
            self.height.saturating_sub(twice).max(0),
        )
    }

    /// Whether the two rectangles overlap.
    pub fn intersects(&self, other: &Self) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }
}

/// Result of fitting a real `Popover` on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopoverFit {
    /// Position actually applied (may be flipped).
    pub position: PositionType,
    /// Desired rectangle in monitor/toplevel coordinates.
    pub rect: ScreenRect,
}
