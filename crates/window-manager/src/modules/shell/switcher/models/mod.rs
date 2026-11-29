pub(crate) use geometry::{Rect, SwitcherLayout};
pub(crate) use overlay::{RenderKey, SwitcherOverlay};
pub(crate) use switcher::{step_target, AltTabEntry, AltTabSwitcher};

pub(crate) mod geometry;
pub(crate) mod overlay;
pub(crate) mod switcher;
#[cfg(test)]
mod switcher_tests;
