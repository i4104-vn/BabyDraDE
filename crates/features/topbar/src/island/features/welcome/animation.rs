use std::cell::Cell;
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, DrawingArea};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::protocol::PointerState;

const FALL_DURATION: Duration = Duration::from_millis(850);
const BOUNCE_UP_DURATION: Duration = Duration::from_millis(150);
const BOUNCE_DOWN_DURATION: Duration = Duration::from_millis(170);
const LOADING_CURSOR_DURATION: Duration = Duration::from_millis(700);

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
    let application = Application::default();

    let window = create_window(&application);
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

fn create_window(application: &Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(application)
        .title("BabyDraDE Welcome Animation")
        .decorated(false)
        .build();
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
    FALL_DURATION + BOUNCE_UP_DURATION + BOUNCE_DOWN_DURATION
}

fn draw_drop(context: &cairo::Context, width: f64, height: f64, elapsed: Duration) {
    let destination = height / 2.0;
    let start = 30.0;
    let elapsed_ms = elapsed.as_millis() as u64;
    let fall_ms = FALL_DURATION.as_millis() as u64;
    let bounce_up_ms = BOUNCE_UP_DURATION.as_millis() as u64;
    let bounce_down_ms = BOUNCE_DOWN_DURATION.as_millis() as u64;
    let y = if elapsed_ms < fall_ms {
        let progress = elapsed_ms as f64 / fall_ms as f64;
        start + (destination - start) * ease_out_cubic(progress)
    } else if elapsed_ms < fall_ms + bounce_up_ms {
        let progress = (elapsed_ms - fall_ms) as f64 / bounce_up_ms as f64;
        destination - 22.0 * ease_out_cubic(progress)
    } else if elapsed_ms < fall_ms + bounce_up_ms + bounce_down_ms {
        let progress = (elapsed_ms - fall_ms - bounce_up_ms) as f64 / bounce_down_ms as f64;
        destination - 22.0 * (1.0 - ease_out_cubic(progress))
    } else {
        destination
    };

    let x = width / 2.0;
    context.set_source_rgba(0.31, 0.67, 1.0, 0.95);
    context.move_to(x, y - 17.0);
    context.curve_to(x + 14.0, y - 2.0, x + 13.0, y + 13.0, x, y + 17.0);
    context.curve_to(x - 13.0, y + 13.0, x - 14.0, y - 2.0, x, y - 17.0);
    let _ = context.fill();
}

fn ease_out_cubic(progress: f64) -> f64 {
    1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(3)
}
