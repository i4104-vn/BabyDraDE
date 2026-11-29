use gtk4::gdk::Rectangle as GdkRectangle;
use gtk4::PositionType;

pub const EDGE_MARGIN: i32 = 8;
pub const ANCHOR_GAP: i32 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrossAlign {
    #[default]
    Start,
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitPolicy {
    #[default]
    Flip,
    KeepSide,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScreenRect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn from_gdk(rect: GdkRectangle) -> Self {
        Self::new(rect.x(), rect.y(), rect.width(), rect.height())
    }

    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.width.max(0))
    }

    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.height.max(0))
    }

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

    pub fn intersects(&self, other: &Self) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopoverFit {
    pub position: PositionType,
    pub rect: ScreenRect,
}
