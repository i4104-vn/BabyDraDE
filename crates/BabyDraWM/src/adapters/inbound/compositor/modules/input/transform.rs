use crate::adapters::inbound::compositor::modules::input::InputContext;
use smithay::{
    backend::input::{AbsolutePositionEvent, InputBackend},
    utils::{Logical, Point, Size},
};

pub(crate) fn transform_absolute_position<B: InputBackend, T: AbsolutePositionEvent<B>>(
    state: &impl InputContext,
    event: &T,
    touch_override: bool,
) -> Option<Point<f64, Logical>> {
    let output = state.space().outputs().next()?;
    let output_geometry = state.space().output_geometry(output)?;
    let transform = if touch_override {
        state
            .touch_transform()
            .unwrap_or_else(|| output.current_transform())
    } else {
        output.current_transform()
    };

    let raw_logical_size: Size<i32, Logical> = output
        .current_mode()
        .map(|m| Size::from((m.size.w, m.size.h)))
        .unwrap_or_else(|| transform.transform_size(output_geometry.size));

    let raw_point = event.position_transformed(raw_logical_size);
    let area_f64 =
        Size::<f64, Logical>::from((raw_logical_size.w as f64, raw_logical_size.h as f64));
    let oriented_point = transform.transform_point_in(raw_point, &area_f64);

    let mut position = oriented_point + output_geometry.loc.to_f64();
    let max_x = (output_geometry.loc.x + output_geometry.size.w) as f64;
    let max_y = (output_geometry.loc.y + output_geometry.size.h) as f64;
    position.x = position.x.clamp(output_geometry.loc.x as f64, max_x);
    position.y = position.y.clamp(output_geometry.loc.y as f64, max_y);

    Some(position)
}
