use super::layout::{EdgeGestureShape, EdgeGestureSide};
use cairo::{Context, LineCap, LineJoin};
use std::f64::consts::FRAC_PI_2;

const QUARTER_ELLIPSE_KAPPA: f64 = 0.552_284_749_8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeGestureStyle {
    pub fill_color: (f64, f64, f64, f64),
    pub arrow_color: (f64, f64, f64, f64),
    pub border_color: Option<(f64, f64, f64, f64)>,
}

impl Default for EdgeGestureStyle {
    fn default() -> Self {
        Self {
            fill_color: (0.0, 0.0, 0.0, 1.0),
            arrow_color: (1.0, 1.0, 1.0, 1.0),
            border_color: Some((1.0, 1.0, 1.0, 0.10)),
        }
    }
}

pub fn draw_edge_gesture(
    context: &Context,
    shape: &EdgeGestureShape,
    style: &EdgeGestureStyle,
) -> Result<(), cairo::Error> {
    if shape.depth < 1.0 || shape.length <= 0.0 {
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

    // Local origin is the finger; local x grows into the screen. The half
    // ellipse spans the whole edge with its apex at the finger.
    let (above, below) = match shape.side {
        EdgeGestureSide::Top => (shape.length - shape.center, shape.center),
        _ => (shape.center, shape.length - shape.center),
    };

    draw_local_backdrop(context, above, below, shape.depth, shape.progress, style)?;

    context.restore()?;
    Ok(())
}

fn draw_local_backdrop(
    context: &Context,
    above: f64,
    below: f64,
    depth: f64,
    progress: f64,
    style: &EdgeGestureStyle,
) -> Result<(), cairo::Error> {
    append_bulge_outline(context, above, below, depth);

    let (r, g, b, a) = style.fill_color;
    let presence = progress.clamp(0.0, 1.0).sqrt();
    let gradient = cairo::LinearGradient::new(0.0, 0.0, depth, 0.0);
    gradient.add_color_stop_rgba(0.0, r, g, b, a * 0.70 * presence);
    gradient.add_color_stop_rgba(0.30, r, g, b, a * 0.45 * presence);
    gradient.add_color_stop_rgba(0.65, r, g, b, a * 0.18 * presence);
    gradient.add_color_stop_rgba(1.0, r, g, b, 0.0);
    context.set_source(&gradient)?;
    context.fill()?;

    if let Some((br, bg, bb, ba)) = style.border_color {
        // The path is still open: stroke only the arc, never the edge chord.
        context.set_source_rgba(br, bg, bb, ba);
        context.set_line_cap(LineCap::Round);
        context.set_line_join(LineJoin::Round);
        context.set_line_width(1.0);
        context.stroke()?;
    }

    if depth > 10.0 {
        draw_chevron(context, depth, progress, style.arrow_color)?;
    }

    Ok(())
}

/// Builds the symmetric closed half ellipse used by callers that do not track a finger.
pub fn edge_bulge_path(context: &Context, length: f64, depth: f64) {
    context.new_path();
    if append_bulge_outline(context, length / 2.0, length / 2.0, depth) {
        context.close_path();
    }
}

fn append_bulge_outline(context: &Context, above: f64, below: f64, depth: f64) -> bool {
    if depth <= 0.0 || above <= 0.0 || below <= 0.0 {
        context.new_path();
        return false;
    }

    let k = QUARTER_ELLIPSE_KAPPA;
    context.new_path();
    context.move_to(0.0, -above);
    context.curve_to(depth * k, -above, depth, -above * k, depth, 0.0);
    context.curve_to(depth, below * k, depth * k, below, 0.0, below);
    true
}

fn draw_chevron(
    context: &Context,
    depth: f64,
    progress: f64,
    color: (f64, f64, f64, f64),
) -> Result<(), cairo::Error> {
    let activated = progress >= 1.0;
    let arrow_x = (depth * 0.46).clamp(8.0, (depth - 12.0).max(8.0));
    let (arm_dx, arm_dy) = if activated { (4.5, 7.5) } else { (3.8, 6.2) };

    let alpha_mult = if activated {
        1.0
    } else {
        (progress * 1.4).clamp(0.2, 0.85)
    };

    context.move_to(arrow_x + arm_dx, -arm_dy);
    context.line_to(arrow_x - arm_dx, 0.0);
    context.line_to(arrow_x + arm_dx, arm_dy);

    context.set_line_cap(LineCap::Round);
    context.set_line_join(LineJoin::Round);
    context.set_line_width(if activated { 2.6 } else { 2.2 });
    context.set_source_rgba(color.0, color.1, color.2, color.3 * alpha_mult);
    context.stroke()
}
