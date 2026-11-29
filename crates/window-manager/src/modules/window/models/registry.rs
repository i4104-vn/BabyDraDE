use std::ops::{Deref, DerefMut};

use smithay::{
    desktop::{Space, Window},
    utils::IsAlive,
    wayland::shell::xdg::ToplevelSurface,
};

pub(crate) struct WindowRegistry {
    pub(crate) entries: Vec<Window>,
    pub(crate) space: Space<Window>,
    is_exiting: fn(&Window) -> bool,
}

impl WindowRegistry {
    pub(crate) fn new(is_exiting: fn(&Window) -> bool) -> Self {
        Self {
            entries: Vec::new(),
            space: Space::default(),
            is_exiting,
        }
    }

    pub(crate) fn active_window(&self, space: &Space<Window>) -> Option<Window> {
        let is_exiting = self.is_exiting;
        self.entries
            .iter()
            .rev()
            .filter(|w| !is_exiting(w))
            .find(|w| w.alive())
            .cloned()
            .or_else(|| space.elements().rev().find(|w| !is_exiting(w)).cloned())
    }

    pub(crate) fn raise(&mut self, window: &Window) {
        if let Some(pos) = self.entries.iter().position(|w| w == window) {
            let win = self.entries.remove(pos);
            self.entries.push(win);
        }
    }

    pub(crate) fn find_window(
        &self,
        surface: &ToplevelSurface,
        space: &Space<Window>,
    ) -> Option<Window> {
        self.entries
            .iter()
            .find(|w| w.toplevel().map(|t| t == surface).unwrap_or(false))
            .cloned()
            .or_else(|| {
                space
                    .elements()
                    .find(|w| w.toplevel().map(|t| t == surface).unwrap_or(false))
                    .cloned()
            })
    }
}

impl Deref for WindowRegistry {
    type Target = Vec<Window>;

    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}

impl DerefMut for WindowRegistry {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.entries
    }
}
