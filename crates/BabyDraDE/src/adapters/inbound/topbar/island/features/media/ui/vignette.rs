use gtk4::prelude::*;

struct EdgeSpec {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    edge_alpha: f64,
    mid_alpha: f64,
}

/// Darkens only the outer third of the artwork so the center keeps its brightness.
pub(super) fn build_edge_vignette() -> gtk4::DrawingArea {
    let vignette = gtk4::DrawingArea::new();
    vignette.set_hexpand(true);
    vignette.set_vexpand(true);
    vignette.set_halign(gtk4::Align::Fill);
    vignette.set_valign(gtk4::Align::Fill);
    vignette.set_can_target(false);
    vignette.add_css_class("media-player-vignette");
    vignette.set_draw_func(|_, cr, width, height| {
        let width = f64::from(width);
        let height = f64::from(height);
        if width <= 0.0 || height <= 0.0 {
            return;
        }

        let fade = 1.0 / 3.0;
        let edges = [
            EdgeSpec {
                x0: 0.0,
                y0: 0.0,
                x1: 0.0,
                y1: height * fade,
                x: 0.0,
                y: 0.0,
                w: width,
                h: height * fade,
                edge_alpha: 0.34,
                mid_alpha: 0.12,
            },
            EdgeSpec {
                x0: 0.0,
                y0: height,
                x1: 0.0,
                y1: height * (1.0 - fade),
                x: 0.0,
                y: height * (1.0 - fade),
                w: width,
                h: height * fade,
                edge_alpha: 0.42,
                mid_alpha: 0.16,
            },
            EdgeSpec {
                x0: 0.0,
                y0: 0.0,
                x1: width * fade,
                y1: 0.0,
                x: 0.0,
                y: 0.0,
                w: width * fade,
                h: height,
                edge_alpha: 0.34,
                mid_alpha: 0.12,
            },
            EdgeSpec {
                x0: width,
                y0: 0.0,
                x1: width * (1.0 - fade),
                y1: 0.0,
                x: width * (1.0 - fade),
                y: 0.0,
                w: width * fade,
                h: height,
                edge_alpha: 0.34,
                mid_alpha: 0.12,
            },
        ];

        for edge in edges {
            let gradient = gtk4::cairo::LinearGradient::new(edge.x0, edge.y0, edge.x1, edge.y1);
            gradient.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, edge.edge_alpha);
            gradient.add_color_stop_rgba(0.48, 0.0, 0.0, 0.0, edge.mid_alpha);
            gradient.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.0);
            cr.rectangle(edge.x, edge.y, edge.w, edge.h);
            let _ = cr.set_source(&gradient);
            let _ = cr.fill();
        }
    });
    vignette
}
