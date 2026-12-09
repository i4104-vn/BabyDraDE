use crate::adapters::inbound::tools::screenshot_editor::models::{
    drawing::{Drawing, Tool},
    EditorState,
};
use animation::gtk::{play, AnimationGeneration, PlayOptions};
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
            if s.crop_w > 5.0 && s.crop_h > 5.0 {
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
            let color = s.current_color;
            let width = s.current_width;
            if let Some(points) = s.active_stroke.take() {
                if points.len() >= 2 {
                    s.drawings.push(Drawing::Stroke {
                        points,
                        color,
                        width,
                    });
                }
            }
        }
        Tool::Rect => {
            if let Some((x, y, w, h)) = s.active_rect.take() {
                if w > 5.0 && h > 5.0 {
                    s.drawings.push(Drawing::Rect {
                        x,
                        y,
                        w,
                        h,
                        color: s.current_color,
                        width: s.current_width,
                    });
                }
            }
        }
        Tool::Ellipse => {
            if let Some((x, y, w, h)) = s.active_rect.take() {
                if w > 5.0 && h > 5.0 {
                    s.drawings.push(Drawing::Ellipse {
                        x,
                        y,
                        w,
                        h,
                        color: s.current_color,
                        width: s.current_width,
                    });
                }
            }
        }
        Tool::Blur => {
            if let Some((x, y, w, h)) = s.active_rect.take() {
                if w > 5.0 && h > 5.0 {
                    s.drawings.push(Drawing::Blur { x, y, w, h });
                }
            }
        }
        Tool::Line => {
            if let Some((x1, y1, x2, y2)) = s.active_line.take() {
                if (x2 - x1).hypot(y2 - y1) > 8.0 {
                    s.drawings.push(Drawing::Line {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: s.current_color,
                        width: s.current_width,
                    });
                }
            }
        }
        Tool::Arrow => {
            if let Some((x1, y1, x2, y2)) = s.active_line.take() {
                if (x2 - x1).hypot(y2 - y1) > 8.0 {
                    s.drawings.push(Drawing::Arrow {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: s.current_color,
                        width: s.current_width,
                    });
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
