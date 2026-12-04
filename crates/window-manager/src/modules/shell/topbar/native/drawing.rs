mod bar;
mod panels;

pub(super) use bar::{draw_topbar, right_pill_x};
pub(super) use panels::{
    draw_clipboard, draw_island, draw_power, draw_quick_settings, draw_settings, draw_tray,
    right_panel_x,
};

pub(super) fn fit_label(
    context: &cairo::Context,
    text: &str,
    max_width: f64,
) -> Result<String, cairo::Error> {
    ui_kit::drawing::fit_text(context, text, max_width)
}
