use crate::adapters::inbound::tools::screenshot_editor::models::EditorState;
use crate::domain::screenshot_editor::{SelectionFinish, Tool};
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
    if s.current_tool == Tool::Select {
        if s.finish_selection() == SelectionFinish::Kept {
            btn_pen.add_css_class("selected");
        }
    } else {
        s.commit_active();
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
