use std::cell::Cell;
use std::f64::consts::PI;
use std::rc::Rc;

use gtk4::cairo;
use gtk4::prelude::*;

fn rounded_rect_path(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w * 0.5).min(h * 0.5);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 3.0 * PI / 2.0);
    cr.close_path();
}

/// Wraps a card widget in an `Overlay` with a pointer-tracking radial spotlight
/// that softly illuminates the surface and brightens the nearest border.
pub fn wrap_with_spotlight(card: &impl IsA<gtk4::Widget>, corner_radius: f64) -> gtk4::Overlay {
    let wref = card.as_ref();
    let overlay = gtk4::Overlay::new();
    overlay.set_hexpand(wref.hexpands());
    overlay.set_vexpand(wref.vexpands());
    overlay.set_halign(wref.halign());
    overlay.set_valign(wref.valign());
    overlay.set_margin_start(wref.margin_start());
    overlay.set_margin_end(wref.margin_end());
    overlay.set_margin_top(wref.margin_top());
    overlay.set_margin_bottom(wref.margin_bottom());
    overlay.set_overflow(gtk4::Overflow::Hidden);

    wref.set_margin_start(0);
    wref.set_margin_end(0);
    wref.set_margin_top(0);
    wref.set_margin_bottom(0);
    overlay.set_child(Some(card));

    let glow = gtk4::DrawingArea::new();
    glow.set_can_target(false);
    glow.set_hexpand(true);
    glow.set_vexpand(true);

    let active = Rc::new(Cell::new(false));
    let pos_x = Rc::new(Cell::new(0.0_f64));
    let pos_y = Rc::new(Cell::new(0.0_f64));

    let active_d = Rc::clone(&active);
    let x_d = Rc::clone(&pos_x);
    let y_d = Rc::clone(&pos_y);
    glow.set_draw_func(move |_, cr, width, height| {
        if !active_d.get() || width <= 2 || height <= 2 {
            return;
        }
        let w = f64::from(width);
        let h = f64::from(height);
        let x = x_d.get();
        let y = y_d.get();
        let dark = crate::is_dark_mode();

        let (r, g, b, fill_a0, fill_a1, border_a0, border_a1) = if dark {
            (1.0, 1.0, 1.0, 0.09, 0.025, 0.42, 0.08)
        } else {
            (0.08, 0.09, 0.12, 0.055, 0.015, 0.30, 0.06)
        };

        // 1. Soft radial interior glow
        let fill_grad = cairo::RadialGradient::new(x, y, 0.0, x, y, 180.0);
        fill_grad.add_color_stop_rgba(0.0, r, g, b, fill_a0);
        fill_grad.add_color_stop_rgba(0.6, r, g, b, fill_a1);
        fill_grad.add_color_stop_rgba(1.0, r, g, b, 0.0);

        rounded_rect_path(cr, 0.5, 0.5, w - 1.0, h - 1.0, corner_radius);
        let _ = cr.set_source(&fill_grad);
        let _ = cr.fill();

        // 2. Nearest-border radial highlight
        let border_grad = cairo::RadialGradient::new(x, y, 0.0, x, y, 140.0);
        border_grad.add_color_stop_rgba(0.0, r, g, b, border_a0);
        border_grad.add_color_stop_rgba(0.7, r, g, b, border_a1);
        border_grad.add_color_stop_rgba(1.0, r, g, b, 0.0);

        rounded_rect_path(cr, 0.5, 0.5, w - 1.0, h - 1.0, corner_radius);
        cr.set_line_width(1.25);
        let _ = cr.set_source(&border_grad);
        let _ = cr.stroke();
    });

    overlay.add_overlay(&glow);
    overlay.set_clip_overlay(&glow, true);

    let motion = gtk4::EventControllerMotion::new();
    let active_e = Rc::clone(&active);
    let x_e = Rc::clone(&pos_x);
    let y_e = Rc::clone(&pos_y);
    let glow_e = glow.clone();
    motion.connect_enter(move |_, x, y| {
        active_e.set(true);
        x_e.set(x);
        y_e.set(y);
        glow_e.queue_draw();
    });

    let active_m = Rc::clone(&active);
    let x_m = Rc::clone(&pos_x);
    let y_m = Rc::clone(&pos_y);
    let glow_m = glow.clone();
    motion.connect_motion(move |_, x, y| {
        active_m.set(true);
        x_m.set(x);
        y_m.set(y);
        glow_m.queue_draw();
    });

    let active_l = Rc::clone(&active);
    let glow_l = glow.clone();
    motion.connect_leave(move |_| {
        active_l.set(false);
        glow_l.queue_draw();
    });

    overlay.add_controller(motion);
    overlay
}
