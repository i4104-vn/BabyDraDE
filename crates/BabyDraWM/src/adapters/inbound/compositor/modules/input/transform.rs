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

    let raw_logical_size: Size<i32, Logical> = output.current_mode().map_or_else(
        || transform.transform_size(output_geometry.size),
        |m| Size::from((m.size.w, m.size.h)),
    );

    let raw_point = event.position_transformed(raw_logical_size);
    let area_f64 =
        Size::<f64, Logical>::from((f64::from(raw_logical_size.w), f64::from(raw_logical_size.h)));
    let oriented_point = transform.transform_point_in(raw_point, &area_f64);

    let mut position = oriented_point + output_geometry.loc.to_f64();
    let max_x = f64::from(output_geometry.loc.x + output_geometry.size.w);
    let max_y = f64::from(output_geometry.loc.y + output_geometry.size.h);
    position.x = position.x.clamp(f64::from(output_geometry.loc.x), max_x);
    position.y = position.y.clamp(f64::from(output_geometry.loc.y), max_y);

    Some(position)
}
