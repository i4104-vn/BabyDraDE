use std::cell::Cell;
use std::f64::consts::PI;
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{Application, DrawingArea, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::protocol::PointerState;
use ui_kit::is_dark_mode;

const FALL_DURATION: Duration = Duration::from_millis(520);
const IMPACT_SQUASH_DURATION: Duration = Duration::from_millis(65);
const BOUNCE_ONE_DURATION: Duration = Duration::from_millis(260);
const BOUNCE_TWO_DURATION: Duration = Duration::from_millis(150);
const SETTLE_DURATION: Duration = Duration::from_millis(90);
const LOADING_CURSOR_DURATION: Duration = Duration::from_millis(900);

const BASE_RADIUS: f64 = 16.0;
const BOUNCE_ONE_HEIGHT: f64 = 34.0;
const BOUNCE_TWO_HEIGHT: f64 = 10.0;
const CIRCLE_BEZIER: f64 = 0.552_284_75;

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
    drawing_area.set_draw_func(move |_, context, width, height| {
        draw_drop(context, width as f64, height as f64, started_at.elapsed());
    });
    window.set_child(Some(&drawing_area));
    window.present();

    let redraw = drawing_area.clone();
    glib::timeout_add_local(Duration::from_millis(16), move || {
        redraw.queue_draw();
        if started_at.elapsed() < drop_duration() {
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });

    glib::timeout_add_local_once(drop_duration(), move || {
        window.close();
        crate::bridge::set_pointer_state(PointerState::Loading);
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
    FALL_DURATION
        + IMPACT_SQUASH_DURATION
        + BOUNCE_ONE_DURATION
        + BOUNCE_TWO_DURATION
        + SETTLE_DURATION
}

struct DropFrame {
    y: f64,
    scale_x: f64,
    scale_y: f64,
    alpha: f64,
}

fn compute_frame(height: f64, elapsed: Duration) -> DropFrame {
    let start = 24.0;
    let destination = height / 2.0;

    let fall_ms = FALL_DURATION.as_secs_f64() * 1000.0;
    let squash_ms = IMPACT_SQUASH_DURATION.as_secs_f64() * 1000.0;
    let bounce1_ms = BOUNCE_ONE_DURATION.as_secs_f64() * 1000.0;
    let bounce2_ms = BOUNCE_TWO_DURATION.as_secs_f64() * 1000.0;
    let settle_ms = SETTLE_DURATION.as_secs_f64() * 1000.0;

    let t_ms = elapsed.as_secs_f64() * 1000.0;

    if t_ms < fall_ms {
        let u = (t_ms / fall_ms).clamp(0.0, 1.0);
        let gravity = u * u;
        let y = start + (destination - start) * gravity;
        let scale_x = 1.0 - 0.10 * u;
        let scale_y = 1.0 + 0.18 * u;
        let alpha = (u / 0.15).clamp(0.0, 1.0);
        DropFrame {
            y,
            scale_x,
            scale_y,
            alpha,
        }
    } else if t_ms < fall_ms + squash_ms {
        let u = ((t_ms - fall_ms) / squash_ms).clamp(0.0, 1.0);
        let squash = (u * PI).sin();
        DropFrame {
            y: destination + 3.5 * squash,
            scale_x: 1.0 + 0.24 * squash,
            scale_y: 1.0 - 0.22 * squash,
            alpha: 1.0,
        }
    } else if t_ms < fall_ms + squash_ms + bounce1_ms {
        let u = ((t_ms - fall_ms - squash_ms) / bounce1_ms).clamp(0.0, 1.0);
        let arc = 4.0 * u * (1.0 - u);
        let y = destination - BOUNCE_ONE_HEIGHT * arc;
        let stretch = (1.0 - arc) * 0.08;
        DropFrame {
            y,
            scale_x: 1.0 - stretch * 0.6,
            scale_y: 1.0 + stretch,
            alpha: 1.0,
        }
    } else if t_ms < fall_ms + squash_ms + bounce1_ms + bounce2_ms {
        let u = ((t_ms - fall_ms - squash_ms - bounce1_ms) / bounce2_ms).clamp(0.0, 1.0);
        let arc = 4.0 * u * (1.0 - u);
        let y = destination - BOUNCE_TWO_HEIGHT * arc;
        DropFrame {
            y,
            scale_x: 1.0,
            scale_y: 1.0,
            alpha: 1.0,
        }
    } else {
        let u =
            ((t_ms - fall_ms - squash_ms - bounce1_ms - bounce2_ms) / settle_ms).clamp(0.0, 1.0);
        DropFrame {
            y: destination,
            scale_x: 1.0 - 0.15 * u,
            scale_y: 1.0 - 0.15 * u,
            alpha: 1.0 - u,
        }
    }
}

fn draw_drop(context: &cairo::Context, width: f64, height: f64, elapsed: Duration) {
    let frame = compute_frame(height, elapsed);
    if frame.alpha <= 0.01 {
        return;
    }

    let x = width / 2.0;
    let rx = BASE_RADIUS * frame.scale_x;
    let ry = BASE_RADIUS * frame.scale_y;
    let bulb_y = frame.y + 4.0 * frame.scale_y;
    let tail_len = 2.4 * BASE_RADIUS * frame.scale_y;
    let tip_y = bulb_y - tail_len;

    context.new_path();
    context.move_to(x, tip_y);
    context.curve_to(
        x + rx * 0.05,
        tip_y + tail_len * 0.36,
        x + rx,
        bulb_y - ry * 0.62,
        x + rx,
        bulb_y,
    );
    context.curve_to(
        x + rx,
        bulb_y + ry * CIRCLE_BEZIER,
        x + rx * CIRCLE_BEZIER,
        bulb_y + ry,
        x,
        bulb_y + ry,
    );
    context.curve_to(
        x - rx * CIRCLE_BEZIER,
        bulb_y + ry,
        x - rx,
        bulb_y + ry * CIRCLE_BEZIER,
        x - rx,
        bulb_y,
    );
    context.curve_to(
        x - rx,
        bulb_y - ry * 0.62,
        x - rx * 0.05,
        tip_y + tail_len * 0.36,
        x,
        tip_y,
    );
    context.close_path();

    let dark = is_dark_mode();
    let (fill, stroke) = if dark {
        ((0.055, 0.055, 0.071, 0.96), (1.0, 1.0, 1.0, 0.18))
    } else {
        ((1.0, 1.0, 1.0, 0.97), (0.0, 0.0, 0.0, 0.14))
    };

    context.set_source_rgba(fill.0, fill.1, fill.2, fill.3 * frame.alpha);
    let _ = context.fill_preserve();
    context.set_source_rgba(stroke.0, stroke.1, stroke.2, stroke.3 * frame.alpha);
    context.set_line_width(1.0);
    let _ = context.stroke();
}
