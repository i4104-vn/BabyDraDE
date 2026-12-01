use std::cell::Cell;
use std::f64::consts::PI;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{Application, DrawingArea, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::protocol::PointerState;
use ui_kit::is_dark_mode;

const FALL_DURATION: Duration = Duration::from_millis(440);
const IMPACT_SQUASH_DURATION: Duration = Duration::from_millis(55);
const BOUNCE_DURATION: Duration = Duration::from_millis(220);
const MORPH_DURATION: Duration = Duration::from_millis(160);
const LOADING_CURSOR_DURATION: Duration = Duration::from_millis(900);

const BASE_RADIUS: f64 = 15.0;
const TARGET_CURSOR_RADIUS: f64 = 5.0;
const BOUNCE_HEIGHT: f64 = 18.0;

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn schedule(delay: Duration) {
    ACTIVE.with(|active| {
        if active.replace(true) {
            return;
        }
        glib::timeout_add_local_once(delay, show);
    });
}

fn show() {
    let window = create_window();
    let drawing_area = DrawingArea::builder().hexpand(true).vexpand(true).build();
    let started_at = Instant::now();
    let dimensions = Rc::new(Cell::new((0.0_f64, 0.0_f64)));
    let draw_dims = dimensions.clone();

    drawing_area.set_draw_func(move |_, context, width, height| {
        let (w, h) = (width as f64, height as f64);
        draw_dims.set((w, h));
        draw_circle(context, w, h, started_at.elapsed());
    });
    window.set_child(Some(&drawing_area));
    window.present();

    let total = drop_duration();
    drawing_area.add_tick_callback(move |widget, _| {
        widget.queue_draw();
        if started_at.elapsed() < total {
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });

    glib::timeout_add_local_once(total, move || {
        let (w, h) = dimensions.get();
        let target = (w > 0.0 && h > 0.0).then_some((w / 2.0, h / 3.0));
        window.close();
        crate::bridge::set_pointer_state_at(PointerState::Loading, target);
        glib::timeout_add_local_once(LOADING_CURSOR_DURATION, || {
            crate::bridge::set_pointer_state(PointerState::Normal);
            finish();
        });
    });
}

fn create_window() -> Window {
    let window = Window::builder()
        .title("BabyDraDE Welcome Animation")
        .decorated(false)
        .build();
    if let Some(app) =
        gtk4::gio::Application::default().and_then(|app| app.downcast::<Application>().ok())
    {
        window.set_application(Some(&app));
    }
    window.set_can_target(false);
    window.init_layer_shell();
    window.set_namespace(Some("babydra-welcome-animation"));
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::None);
    window.set_exclusive_zone(0);
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
        window.set_margin(edge, 0);
    }
    window
}

fn finish() {
    ACTIVE.with(|active| active.set(false));
}

fn drop_duration() -> Duration {
    FALL_DURATION + IMPACT_SQUASH_DURATION + BOUNCE_DURATION + MORPH_DURATION
}

struct CircleFrame {
    y: f64,
    scale_x: f64,
    scale_y: f64,
    alpha: f64,
    ring_alpha: f64,
}

fn compute_frame(height: f64, elapsed: Duration) -> CircleFrame {
    let start = 24.0;
    let destination = height / 3.0;

    let fall_ms = FALL_DURATION.as_secs_f64() * 1000.0;
    let squash_ms = IMPACT_SQUASH_DURATION.as_secs_f64() * 1000.0;
    let bounce_ms = BOUNCE_DURATION.as_secs_f64() * 1000.0;
    let morph_ms = MORPH_DURATION.as_secs_f64() * 1000.0;

    let mut t = elapsed.as_secs_f64() * 1000.0;

    if t < fall_ms {
        let u = (t / fall_ms).clamp(0.0, 1.0);
        let gravity = u * u;
        return CircleFrame {
            y: start + (destination - start) * gravity,
            scale_x: 1.0 - 0.06 * u,
            scale_y: 1.0 + 0.09 * u,
            alpha: (u / 0.12).clamp(0.0, 1.0),
            ring_alpha: 0.0,
        };
    }
    t -= fall_ms;

    if t < squash_ms {
        let u = (t / squash_ms).clamp(0.0, 1.0);
        let squash = (u * PI).sin();
        return CircleFrame {
            y: destination + BASE_RADIUS * 0.16 * squash,
            scale_x: 1.0 + 0.20 * squash,
            scale_y: 1.0 - 0.16 * squash,
            alpha: 1.0,
            ring_alpha: 0.0,
        };
    }
    t -= squash_ms;

    if t < bounce_ms {
        let u = (t / bounce_ms).clamp(0.0, 1.0);
        let arc = 4.0 * u * (1.0 - u);
        let stretch = (1.0 - arc) * 0.05;
        return CircleFrame {
            y: destination - BOUNCE_HEIGHT * arc,
            scale_x: 1.0 - stretch * 0.5,
            scale_y: 1.0 + stretch,
            alpha: 1.0,
            ring_alpha: 0.0,
        };
    }
    t -= bounce_ms;

    let u = (t / morph_ms).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - u) * (1.0 - u);
    let target_scale = TARGET_CURSOR_RADIUS / BASE_RADIUS;
    let scale = 1.0 + (target_scale - 1.0) * eased;
    CircleFrame {
        y: destination,
        scale_x: scale,
        scale_y: scale,
        alpha: 1.0 - eased * 0.85,
        ring_alpha: (eased * 1.6).min(1.0) * (1.0 - u * 0.4),
    }
}

fn draw_circle(context: &cairo::Context, width: f64, height: f64, elapsed: Duration) {
    let frame = compute_frame(height, elapsed);
    let x = width / 2.0;

    let dark = is_dark_mode();
    let (fill, stroke) = if dark {
        ((0.055, 0.055, 0.071, 0.96), (1.0, 1.0, 1.0, 0.20))
    } else {
        ((1.0, 1.0, 1.0, 0.97), (0.0, 0.0, 0.0, 0.16))
    };

    if frame.alpha > 0.01 {
        let _ = context.save();
        context.translate(x, frame.y);
        context.scale(frame.scale_x, frame.scale_y);
        context.new_path();
        context.arc(0.0, 0.0, BASE_RADIUS, 0.0, 2.0 * PI);
        context.close_path();

        context.set_source_rgba(fill.0, fill.1, fill.2, fill.3 * frame.alpha);
        let _ = context.fill_preserve();
        context.set_source_rgba(stroke.0, stroke.1, stroke.2, stroke.3 * frame.alpha);
        context.set_line_width(1.0);
        let _ = context.stroke();
        let _ = context.restore();
    }

    if frame.ring_alpha > 0.01 {
        let _ = context.save();
        context.translate(x, frame.y);
        context.new_path();
        context.arc(0.0, 0.0, 7.5, -0.4, PI * 1.15);
        context.set_source_rgba(1.0, 1.0, 1.0, 0.92 * frame.ring_alpha);
        context.set_line_cap(cairo::LineCap::Round);
        context.set_line_width(2.2);
        let _ = context.stroke();
        let _ = context.restore();
    }
}
