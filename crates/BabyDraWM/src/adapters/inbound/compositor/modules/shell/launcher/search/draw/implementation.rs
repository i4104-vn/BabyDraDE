pub(super) use super::super::layout::SearchLayout;
pub(super) use super::super::state::SearchState;
pub(super) use super::super::{SearchCategory, SearchItem};
pub(super) use animation::Easing;
pub(super) use cairo::{Context, FontSlant, FontWeight};
pub(super) use common::constants::launcher::{
    HAIRLINE, SEARCH_CARET_SCROLL_PAD, SEARCH_CARET_WIDTH, SEARCH_ELEMENT_FLY_DISTANCE,
    SEARCH_FONT_SIZE, SEARCH_HEADER_FONT_SIZE, SEARCH_HEADER_HEIGHT, SEARCH_ICON_SIZE,
    SEARCH_ROW_HEIGHT, SEARCH_SELECTION_BAR,
};
pub(super) use gtk4::gdk::prelude::GdkCairoContextExt;
pub(super) use ui_kit::drawing::{draw_text, fit_text, paint_rounded, rounded_rect, set_bold_font};

pub(super) type Color = (f64, f64, f64, f64);

pub(super) fn fade(color: Color, alpha: f64) -> Color {
    (color.0, color.1, color.2, color.3 * alpha)
}

pub(super) fn set_regular_font(context: &Context, size: f64) {
    context.select_font_face("Sans", FontSlant::Normal, FontWeight::Normal);
    context.set_font_size(size);
}

pub(super) fn centered_baseline(
    context: &Context,
    top: f64,
    height: f64,
) -> Result<f64, cairo::Error> {
    let font = context.font_extents()?;
    Ok(top + (height - (font.ascent() + font.descent())) / 2.0 + font.ascent())
}

pub(super) fn element_alpha(presence: f64, progress: f64) -> f64 {
    presence * Easing::EaseOutCubic.apply(progress)
}

pub(super) fn element_dy(progress: f64) -> f64 {
    (1.0 - Easing::EaseOutBack.apply(progress)) * SEARCH_ELEMENT_FLY_DISTANCE
}

pub(super) fn prefix(text: &str, characters: usize) -> String {
    text.chars().take(characters).collect()
}

#[cfg(test)]
mod tests {
    use super::super::panel::draw_panel;
    use super::*;
    use cairo::ImageSurface;

    #[test]
    fn draws_a_flat_panel_without_error() {
        let surface = ImageSurface::create(cairo::Format::ARgb32, 800, 600).expect("surface");
        let context = Context::new(&surface).expect("context");
        let mut state = SearchState::new();
        state.text_mut().insert("a");
        state.sync(&[]);
        let layout = SearchLayout::compute(800.0, 600.0, state.content_height());
        assert!(draw_panel(&context, &state, &layout, 1.0).is_ok());
    }
}
