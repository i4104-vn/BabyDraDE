use crate::adapters::inbound::tools::screenshot_editor::models::EditorState;
use animation::gtk::AnimationGeneration;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) struct ToolbarContext {
    pub(crate) state: Rc<RefCell<EditorState>>,
    pub(crate) window: gtk4::ApplicationWindow,
    pub(crate) canvas: gtk4::DrawingArea,
    pub(crate) wrapper: gtk4::Box,
    pub(crate) anim_generation: AnimationGeneration,
}

pub(crate) struct ToolbarParts {
    pub(crate) action_bar: gtk4::Box,
    pub(crate) pen: gtk4::Button,
    pub(crate) color_popover: gtk4::Popover,
}
