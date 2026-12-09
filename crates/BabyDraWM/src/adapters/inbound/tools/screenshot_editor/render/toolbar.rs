use super::buttons::{append_separator, toolbar_button};
use super::{color, tools};
use super::{ToolbarContext, ToolbarParts};
use crate::adapters::inbound::tools::screenshot_editor::handle::clipboard::copy_to_clipboard;
use crate::adapters::inbound::tools::screenshot_editor::handle::drawing_handler::trigger_save;
use crate::adapters::inbound::tools::screenshot_editor::models::drawing::Tool;
use animation::gtk::{play, PlayOptions};
use gtk4::prelude::*;

fn wire_reset(ctx: &ToolbarContext, button: &gtk4::Button) {
    let state_reset = ctx.state.clone();
    let toolbar_wrapper_reset = ctx.wrapper.clone();
    let canvas_reset = ctx.canvas.clone();
    let gen = ctx.anim_generation.clone();
    button.connect_clicked(move |_| {
        let mut s = state_reset.borrow_mut();
        s.has_selection = false;
        s.crop_x = 0.0;
        s.crop_y = 0.0;
        s.crop_w = 0.0;
        s.crop_h = 0.0;
        s.drawings.clear();
        s.selected_drawing = None;
        s.active_stroke = None;
        s.active_rect = None;
        s.active_line = None;
        s.current_tool = Tool::Select;
        drop(s);

        let guard = gen.begin();
        let start_opacity = toolbar_wrapper_reset.opacity();
        let finished = toolbar_wrapper_reset.clone();
        let cancelled = toolbar_wrapper_reset.clone();
        play(
            &toolbar_wrapper_reset,
            crate::domain::motion::screenshot_toolbar_exit(start_opacity),
            PlayOptions::new()
                .on_complete(move || {
                    finished.set_opacity(0.0);
                    finished.set_visible(false);
                })
                .on_cancel(move || cancelled.set_opacity(start_opacity))
                .cancel(guard),
        );

        canvas_reset.queue_draw();
    });
}

fn wire_actions(
    ctx: &ToolbarContext,
    copy: &gtk4::Button,
    save: &gtk4::Button,
    cancel: &gtk4::Button,
) {
    let state_copy = ctx.state.clone();
    let win_copy = ctx.window.clone();
    copy.connect_clicked(move |_| {
        if copy_to_clipboard(&state_copy.borrow(), &win_copy) {
            win_copy.close();
        }
    });

    let state_save = ctx.state.clone();
    let win_save = ctx.window.clone();
    save.connect_clicked(move |_| {
        if trigger_save(&state_save.borrow()) {
            win_save.close();
        }
    });

    let win_cancel = ctx.window.clone();
    cancel.connect_clicked(move |_| {
        win_cancel.close();
    });
}

pub(super) fn build(ctx: &ToolbarContext) -> ToolbarParts {
    let toolbar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    toolbar.add_css_class("screenshot-toolbar");

    let btn_reset = toolbar_button("refresh", &services::trans("screenshot.reset_tooltip"));
    let btn_pen = toolbar_button("edit", &services::trans("screenshot.pen_tooltip"));
    let btn_shape = toolbar_button("rect", &services::trans("screenshot.shape_tooltip"));
    let btn_blur = toolbar_button("blur", &services::trans("screenshot.blur_tooltip"));
    let btn_eraser = toolbar_button("eraser", &services::trans("screenshot.eraser_tooltip"));

    let (color_btn, color_popover) = color::build(&ctx.state, &ctx.canvas);
    let tool_buttons = vec![
        btn_pen.clone(),
        btn_shape.clone(),
        btn_blur.clone(),
        btn_eraser.clone(),
    ];

    wire_reset(ctx, &btn_reset);
    tools::wire(
        &ctx.state,
        &btn_pen,
        &btn_shape,
        &btn_blur,
        &btn_eraser,
        &tool_buttons,
    );

    let btn_copy = toolbar_button("copy", &services::trans("screenshot.copy_tooltip"));
    let btn_save = toolbar_button("download", &services::trans("screenshot.save_tooltip"));
    btn_save.add_css_class("save");
    let btn_cancel = toolbar_button("close", &services::trans("screenshot.cancel_tooltip"));
    btn_cancel.add_css_class("close");
    wire_actions(ctx, &btn_copy, &btn_save, &btn_cancel);

    toolbar.append(&btn_reset);
    append_separator(&toolbar);
    for btn in [&btn_pen, &btn_shape, &btn_blur, &btn_eraser] {
        toolbar.append(btn);
    }
    append_separator(&toolbar);
    toolbar.append(&color_btn);
    append_separator(&toolbar);
    toolbar.append(&btn_copy);
    toolbar.append(&btn_save);
    toolbar.append(&btn_cancel);

    ToolbarParts {
        action_bar: toolbar,
        pen: btn_pen,
        color_popover,
    }
}
