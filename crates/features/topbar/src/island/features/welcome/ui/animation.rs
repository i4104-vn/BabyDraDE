use std::cell::Cell;
use std::f64::consts::PI;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{Application, DrawingArea, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::protocol::PointerState;
use ui_kit::is_dark_mode;

const START_DELAY: Duration = Duration::from_millis(1000);
const FALL_DURATION: Duration = Duration::from_millis(340);
const SETTLE_DURATION: Duration = Duration::from_millis(500);
const MORPH_DURATION: Duration = Duration::from_millis(160);
const LOADING_CURSOR_DURATION: Duration = Duration::from_millis(2000);

const DROP_START_Y: f64 = 18.0;
const DROP_TARGET_Y: f64 = 96.0;
const BASE_RADIUS: f64 = 8.0;
const TARGET_CURSOR_RADIUS: f64 = 5.0;

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
}

/// Schedule the welcome animation to start after the delay.
pub fn schedule(delay: Duration) {
    ACTIVE.with(|active| {
        if active.replace(true) {
            return;
        }
        glib::timeout_add_local_once(delay + START_DELAY, show);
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
        let (w, _) = dimensions.get();
        let target = (w > 0.0).then_some((w / 2.0, DROP_TARGET_Y + 12.0));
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
    FALL_DURATION + SETTLE_DURATION + MORPH_DURATION
}

struct CircleFrame {
    y: f64,
    scale_x: f64,
    scale_y: f64,
    alpha: f64,
    ring_alpha: f64,
}

fn compute_frame(_height: f64, elapsed: Duration) -> CircleFrame {
    let fall_ms = FALL_DURATION.as_secs_f64() * 1000.0;
    let settle_ms = SETTLE_DURATION.as_secs_f64() * 1000.0;
    let morph_ms = MORPH_DURATION.as_secs_f64() * 1000.0;

    let mut t = elapsed.as_secs_f64() * 1000.0;

    if t < fall_ms {
        let u = (t / fall_ms).clamp(0.0, 1.0);
        let eased = u * u * (3.0 - 2.0 * u);
        let stretch = (u * PI).sin();
        return CircleFrame {
            y: DROP_START_Y + (DROP_TARGET_Y - DROP_START_Y) * eased,
            scale_x: 1.0 - 0.10 * stretch,
            scale_y: 1.0 + 0.24 * stretch,
            alpha: (u / 0.18).clamp(0.0, 1.0),
            ring_alpha: 0.0,
        };
    }
    t -= fall_ms;

    if t < settle_ms {
        let u = (t / settle_ms).clamp(0.0, 1.0);
        let decay = 1.0 - u;
        let bounce = (u * PI).sin() * decay;
        return CircleFrame {
            y: DROP_TARGET_Y + 2.5 * bounce,
            scale_x: 1.0 + 0.10 * bounce,
            scale_y: 1.0 - 0.08 * bounce,
            alpha: 1.0,
            ring_alpha: 0.0,
        };
    }
    t -= settle_ms;

    let u = (t / morph_ms).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - u) * (1.0 - u);
    let target_scale = TARGET_CURSOR_RADIUS / BASE_RADIUS;
    let scale = 1.0 + (target_scale - 1.0) * eased;
    CircleFrame {
        y: DROP_TARGET_Y,
        scale_x: scale,
        scale_y: scale,
        alpha: 1.0 - eased * 0.85,
        ring_alpha: (eased * 1.6).min(1.0) * (1.0 - u * 0.4),
    }
}

fn draw_circle(context: &cairo::Context, width: f64, _height: f64, elapsed: Duration) {
    let frame = compute_frame(0.0, elapsed);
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
