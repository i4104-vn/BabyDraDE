use super::commit::finish_drag;
use crate::adapters::inbound::tools::screenshot_editor::models::EditorState;
use animation::gtk::AnimationGeneration;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) fn setup_drag(
    drawing_area: &gtk4::DrawingArea,
    state: Rc<RefCell<EditorState>>,
    toolbar_wrapper: &gtk4::Box,
    btn_pen: &gtk4::Button,
    anim_generation: AnimationGeneration,
) {
    let drag_gesture = gtk4::GestureDrag::new();

    let state_begin = state.clone();
    let canvas_begin = drawing_area.clone();
    let toolbar_begin = toolbar_wrapper.clone();
    drag_gesture.connect_drag_begin(move |_, x, y| {
        begin_drag(&state_begin, &canvas_begin, &toolbar_begin, x, y);
    });

    let state_update = state.clone();
    let canvas_update = drawing_area.clone();
    drag_gesture.connect_drag_update(move |_, dx, dy| {
        update_drag(&state_update, &canvas_update, dx, dy);
    });

    let canvas_end = drawing_area.clone();
    let toolbar_end = toolbar_wrapper.clone();
    let btn_pen_end = btn_pen.clone();
    let gen = anim_generation.clone();
    drag_gesture.connect_drag_end(move |_, _, _| {
        finish_drag(&state, &canvas_end, &toolbar_end, &btn_pen_end, &gen);
    });

    drawing_area.add_controller(drag_gesture);
}

fn begin_drag(
    state: &Rc<RefCell<EditorState>>,
    canvas: &gtk4::DrawingArea,
    toolbar: &gtk4::Box,
    start_x: f64,
    start_y: f64,
) {
    let mut s_mut = state.borrow_mut();
    let s = &mut *s_mut;
    if !s.begin_interaction(start_x, start_y) {
        return;
    }
    if s.is_selecting {
        toolbar.set_visible(false);
    }
    drop(s_mut);
    canvas.queue_draw();
}

fn update_drag(
    state: &Rc<RefCell<EditorState>>,
    canvas: &gtk4::DrawingArea,
    offset_x: f64,
    offset_y: f64,
) {
    state.borrow_mut().update_interaction(offset_x, offset_y);
    canvas.queue_draw();
}
