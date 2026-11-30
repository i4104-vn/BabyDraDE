use super::layout::{EdgeGestureShape, EdgeGestureSide};
use cairo::{Context, LineCap, LineJoin};
use std::f64::consts::FRAC_PI_2;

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
    context.fill()?;

    if let Some((br, bg, bb, ba)) = style.border_color {
        // Stroke only the curved edge; the chord sits on the screen border
        // and would otherwise leave a sharp straight line at both ends.
        edge_outline_path(context, length, depth);
        context.set_source_rgba(br, bg, bb, ba);
        context.set_line_cap(LineCap::Round);
        context.set_line_join(LineJoin::Round);
        context.set_line_width(1.2);
        context.stroke()?;
    }

    if depth > 10.0 {
        draw_chevron(context, depth, progress, style.arrow_color)?;
    }

    Ok(())
}

/// Builds the closed bulge: a round tip joined to two tails that flare out
/// towards the screen edge (`x = 0`).
pub fn edge_bulge_path(context: &Context, length: f64, depth: f64) {
    context.new_path();
    if append_bulge_outline(context, length, depth) {
        context.close_path();
    }
}

/// Open version of [`edge_bulge_path`] used for the border stroke, so the
/// chord along the screen edge is never stroked.
fn edge_outline_path(context: &Context, length: f64, depth: f64) {
    context.new_path();
    let _ = append_bulge_outline(context, length, depth);
}

fn append_bulge_outline(context: &Context, length: f64, depth: f64) -> bool {
    let Some((inset, radius)) = bulge_tip(length, depth) else {
        return false;
    };
    let half_len = length / 2.0;
    let flare = (half_len - radius) * 0.55;
    let approach = inset * 0.55;

    context.move_to(0.0, -half_len);
    context.curve_to(
        0.0,
        -half_len + flare,
        inset - approach,
        -radius,
        inset,
        -radius,
    );
    context.arc(inset, 0.0, radius, -FRAC_PI_2, FRAC_PI_2);
    context.curve_to(
        inset - approach,
        radius,
        0.0,
        half_len - flare,
        0.0,
        half_len,
    );
    true
}

fn bulge_tip(length: f64, depth: f64) -> Option<(f64, f64)> {
    if depth <= 0.0 || length <= 0.0 {
        return None;
    }
    let radius = (depth * 0.5).min(length * 0.4);
    Some((depth - radius, radius))
}

fn draw_chevron(
    context: &Context,
    depth: f64,
    progress: f64,
    color: (f64, f64, f64, f64),
) -> Result<(), cairo::Error> {
    let activated = progress >= 1.0;
    // `f64::clamp` panics when min > max; shallow bulges (depth < 20) would
    // otherwise pass a negative upper bound and crash the render loop.
    let arrow_x = (depth * 0.46).clamp(8.0, (depth - 12.0).max(8.0));

    let (arm_dx, arm_dy) = if activated { (4.5, 7.5) } else { (3.8, 6.2) };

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
