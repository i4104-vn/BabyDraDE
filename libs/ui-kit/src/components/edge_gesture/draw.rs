use std::f64::consts::FRAC_PI_2;

use cairo::{Context, LineCap, LineJoin};

use super::layout::{EdgeGestureShape, EdgeGestureSide};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeGestureStyle {
    pub fill_color: (f64, f64, f64, f64),
    pub arrow_color: (f64, f64, f64, f64),
    pub border_color: Option<(f64, f64, f64, f64)>,
}

impl Default for EdgeGestureStyle {
    fn default() -> Self {
        Self {
            fill_color: (0.11, 0.11, 0.14, 0.95),
            arrow_color: (1.0, 1.0, 1.0, 1.0),
            border_color: Some((1.0, 1.0, 1.0, 0.12)),
        }
    }
}

pub fn draw_edge_gesture(
    context: &Context,
    shape: &EdgeGestureShape,
    style: &EdgeGestureStyle,
) -> Result<(), cairo::Error> {
    if shape.depth < 1.0 {
        return Ok(());
    }

    context.save()?;

    match shape.side {
        EdgeGestureSide::Left => {
            context.translate(shape.edge_pos, shape.center);
        }
        EdgeGestureSide::Right => {
            context.translate(shape.edge_pos, shape.center);
            context.scale(-1.0, 1.0);
        }
        EdgeGestureSide::Top => {
            context.translate(shape.center, shape.edge_pos);
            context.rotate(FRAC_PI_2);
        }
        EdgeGestureSide::Bottom => {
            context.translate(shape.center, shape.edge_pos);
            context.rotate(-FRAC_PI_2);
        }
    }

    draw_local_bulge(context, shape.length, shape.depth, shape.progress, style)?;

    context.restore()?;
    Ok(())
}

fn draw_local_bulge(
    context: &Context,
    length: f64,
    depth: f64,
    progress: f64,
    style: &EdgeGestureStyle,
) -> Result<(), cairo::Error> {
    edge_bulge_path(context, length, depth);

    let (r, g, b, a) = style.fill_color;
    context.set_source_rgba(r, g, b, a);
    context.fill_preserve()?;

    if let Some((br, bg, bb, ba)) = style.border_color {
        context.set_source_rgba(br, bg, bb, ba);
        context.set_line_width(1.0);
        context.stroke()?;
    } else {
        context.new_path();
    }

    if depth > 10.0 {
        draw_chevron(context, depth, progress, style.arrow_color)?;
    }

    Ok(())
}

pub fn edge_bulge_path(context: &Context, length: f64, depth: f64) {
    let half_len = length / 2.0;
    context.new_path();
    context.move_to(0.0, -half_len);

    context.curve_to(
        0.0,
        -half_len + length * 0.14,
        depth * 0.08,
        -half_len + length * 0.26,
        depth * 0.28,
        -length * 0.22,
    );

    context.curve_to(
        depth * 0.60,
        -length * 0.10,
        depth,
        -length * 0.04,
        depth,
        0.0,
    );

    context.curve_to(
        depth,
        length * 0.04,
        depth * 0.60,
        length * 0.10,
        depth * 0.28,
        length * 0.22,
    );

    context.curve_to(
        depth * 0.08,
        half_len - length * 0.26,
        0.0,
        half_len - length * 0.14,
        0.0,
        half_len,
    );

    context.line_to(0.0, -half_len);
    context.close_path();
}

fn draw_chevron(
    context: &Context,
    depth: f64,
    progress: f64,
    color: (f64, f64, f64, f64),
) -> Result<(), cairo::Error> {
    let activated = progress >= 1.0;
    let arrow_x = (depth * 0.46).clamp(8.0, depth - 12.0);

    let (arm_dx, arm_dy) = if activated {
        (4.5, 7.5)
    } else {
        (3.8, 6.2)
    };

    let alpha_mult = if activated {
        1.0
    } else {
        (progress * 1.4).clamp(0.2, 0.85)
    };

    let line_width = if activated { 2.6 } else { 2.2 };

    context.move_to(arrow_x + arm_dx, -arm_dy);
    context.line_to(arrow_x - arm_dx, 0.0);
    context.line_to(arrow_x + arm_dx, arm_dy);

    context.set_line_cap(LineCap::Round);
    context.set_line_join(LineJoin::Round);
    context.set_line_width(line_width);
    context.set_source_rgba(color.0, color.1, color.2, color.3 * alpha_mult);
    context.stroke()
}
