pub(crate) use geometry::{Rect, SwitcherLayout};
pub(crate) use switcher::{step_target, AltTabEntry, AltTabSwitcher, RenderKey, SwitcherOverlay};
pub(crate) mod geometry;
pub(crate) mod switcher;
#[cfg(test)]
mod switcher_tests;
