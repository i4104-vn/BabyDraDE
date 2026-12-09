use super::{click, drag};
use crate::adapters::inbound::tools::screenshot_editor::models::EditorState;
use animation::gtk::AnimationGeneration;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn setup_editor_gest(
    drawing_area: &gtk4::DrawingArea,
    state: Rc<RefCell<EditorState>>,
    toolbar_wrapper: &gtk4::Box,
    btn_pen: &gtk4::Button,
    style_popover: &gtk4::Popover,
    anim_generation: AnimationGeneration,
) {
    drag::setup_drag(
        drawing_area,
        state.clone(),
        toolbar_wrapper,
        btn_pen,
        anim_generation,
    );
    click::setup_click(drawing_area, state, style_popover);
}
