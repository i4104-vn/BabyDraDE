use crate::adapters::inbound::tools::screenshot_editor::models::EditorState;
use crate::domain::screenshot_editor::{Drawing, Tool};
use animation::gtk::{play, AnimationGeneration, PlayOptions};
use common::constants::screenshot::MIN_SHAPE_SIZE;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) fn finish_drag(
    state: &Rc<RefCell<EditorState>>,
    canvas: &gtk4::DrawingArea,
    toolbar: &gtk4::Box,
    btn_pen: &gtk4::Button,
    anim_generation: &AnimationGeneration,
) {
    let mut s_mut = state.borrow_mut();
    let s = &mut *s_mut;
    let had_selection_before = s.has_selection;
    match s.current_tool {
        Tool::Select => {
            s.is_selecting = false;
            if s.crop_w > MIN_SHAPE_SIZE && s.crop_h > MIN_SHAPE_SIZE {
                s.current_tool = Tool::Pen;
                btn_pen.add_css_class("selected");
            } else {
                s.has_selection = false;
                s.crop_x = 0.0;
                s.crop_y = 0.0;
                s.crop_w = 0.0;
                s.crop_h = 0.0;
            }
        }
        Tool::Pen => {
            if let Some(points) = s.active_stroke.take() {
                if let Some(drawing) = Drawing::stroke(points, s.current_color, s.current_width) {
                    s.drawings.push(drawing);
                }
            }
        }
        Tool::Rect => {
            if let Some((x, y, w, h)) = s.active_rect.take() {
                if let Some(drawing) = Drawing::rect(x, y, w, h, s.current_color, s.current_width) {
                    s.drawings.push(drawing);
                }
            }
        }
        Tool::Ellipse => {
            if let Some((x, y, w, h)) = s.active_rect.take() {
                if let Some(drawing) =
                    Drawing::ellipse(x, y, w, h, s.current_color, s.current_width)
                {
                    s.drawings.push(drawing);
                }
            }
        }
        Tool::Blur => {
            if let Some((x, y, w, h)) = s.active_rect.take() {
                if let Some(drawing) = Drawing::blur(x, y, w, h) {
                    s.drawings.push(drawing);
                }
            }
        }
        Tool::Line => {
            if let Some((x1, y1, x2, y2)) = s.active_line.take() {
                if let Some(drawing) =
                    Drawing::line(x1, y1, x2, y2, s.current_color, s.current_width)
                {
                    s.drawings.push(drawing);
                }
            }
        }
        Tool::Arrow => {
            if let Some((x1, y1, x2, y2)) = s.active_line.take() {
                if let Some(drawing) =
                    Drawing::arrow(x1, y1, x2, y2, s.current_color, s.current_width)
                {
                    s.drawings.push(drawing);
                }
            }
        }
        Tool::Eraser => {}
    }

    let has_selection = s.has_selection;
    drop(s_mut);

    if has_selection != had_selection_before || (!toolbar.is_visible() && has_selection) {
        let guard = anim_generation.begin();
        if has_selection {
            toolbar.set_opacity(0.0);
            toolbar.set_visible(true);
            let cancelled = toolbar.clone();
            play(
                toolbar,
                crate::domain::motion::screenshot_toolbar_enter(),
                PlayOptions::new()
                    .on_cancel(move || cancelled.set_opacity(1.0))
                    .cancel(guard),
            );
        } else if toolbar.is_visible() {
            let start_opacity = toolbar.opacity();
            let finished = toolbar.clone();
            let cancelled = toolbar.clone();
            play(
                toolbar,
                crate::domain::motion::screenshot_toolbar_exit(start_opacity),
                PlayOptions::new()
                    .on_complete(move || {
                        finished.set_opacity(0.0);
                        finished.set_visible(false);
                    })
                    .on_cancel(move || cancelled.set_opacity(start_opacity))
                    .cancel(guard),
            );
        }
    }

    canvas.queue_draw();
}
