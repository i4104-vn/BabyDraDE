use std::collections::HashMap;

use smithay::{
    backend::renderer::element::memory::MemoryRenderBuffer,
    input::pointer::CursorIcon,
    utils::{Physical, Point},
};

pub(super) const PRELOADED_ICONS: &[CursorIcon] = &[
    CursorIcon::Default,
    CursorIcon::ContextMenu,
    CursorIcon::Help,
    CursorIcon::Pointer,
    CursorIcon::Progress,
    CursorIcon::Wait,
    CursorIcon::Cell,
    CursorIcon::Crosshair,
    CursorIcon::Text,
    CursorIcon::VerticalText,
    CursorIcon::Alias,
    CursorIcon::Copy,
    CursorIcon::Move,
    CursorIcon::NoDrop,
    CursorIcon::NotAllowed,
    CursorIcon::Grab,
    CursorIcon::Grabbing,
    CursorIcon::EResize,
    CursorIcon::NResize,
    CursorIcon::NeResize,
    CursorIcon::NwResize,
    CursorIcon::SResize,
    CursorIcon::SeResize,
    CursorIcon::SwResize,
    CursorIcon::WResize,
    CursorIcon::EwResize,
    CursorIcon::NsResize,
    CursorIcon::NeswResize,
    CursorIcon::NwseResize,
    CursorIcon::ColResize,
    CursorIcon::RowResize,
    CursorIcon::AllScroll,
    CursorIcon::ZoomIn,
    CursorIcon::ZoomOut,
    CursorIcon::DndAsk,
    CursorIcon::AllResize,
];

pub(super) struct LoadedCursor {
    pub(super) buffer: MemoryRenderBuffer,
    pub(super) hotspot: Point<i32, Physical>,
}

pub(crate) struct Cursor {
    pub(super) theme: String,
    pub(super) size: u32,
    pub(super) hotspot_x: u32,
    pub(super) hotspot_y: u32,
    pub(super) cache: HashMap<CursorIcon, LoadedCursor>,
    pub(super) fallback: LoadedCursor,
    pub(super) current: CursorIcon,
}

impl Default for Cursor {
    fn default() -> Self {
        Self::new()
    }
}
