
use ui_kit::components::dock::DockLayout;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Rect {
    pub(crate) fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width: width.max(1.0),
            height: height.max(1.0),
        }
    }
}

pub(crate) struct SwitcherLayout {
    pub(crate) panel: DockLayout,
    pub(crate) selected: usize,
    pub(crate) preview: Rect,
    pub(crate) preview_alpha: f64,
}
