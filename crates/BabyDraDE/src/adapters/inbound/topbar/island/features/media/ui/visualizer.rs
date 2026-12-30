use super::super::cava::CavaSource;
use animation::gtk::run_audio_visualizer_with_levels;
use common::constants::visual::animation::{
    VISUALIZER_BAR_COUNT, VISUALIZER_BAR_WIDTH, VISUALIZER_BASE_BAR_HEIGHT,
    VISUALIZER_MAX_BAR_HEIGHT,
};
use common::enums::PlaybackState;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const POPOVER_CAVA_BAR_COUNT: usize = 32;
const POPOVER_CAVA_HEIGHT: i32 = 22;

pub fn create_visualizer() -> (gtk4::Box, Rc<Cell<bool>>, Rc<RefCell<CavaSource>>) {
    let visualizer_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(2)
        .css_classes(["notch-visualizer"])
        .valign(gtk4::Align::Center)
        .build();
    visualizer_box.set_size_request(-1, VISUALIZER_MAX_BAR_HEIGHT as i32);
    visualizer_box.set_valign(gtk4::Align::Center);

    let mut bars = Vec::new();
    for _ in 0..VISUALIZER_BAR_COUNT {
        let bar = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        bar.add_css_class("visualizer-bar");
        bar.set_size_request(VISUALIZER_BAR_WIDTH, VISUALIZER_BASE_BAR_HEIGHT as i32);
        bar.set_valign(gtk4::Align::Center);
        visualizer_box.append(&bar);
        bars.push(bar);
    }

    let is_playing = Rc::new(Cell::new(false));
    let source = Rc::new(RefCell::new(CavaSource::new()));
    let tick_source = Rc::clone(&source);
    let animation_targets = bars
        .iter()
        .map(|bar| bar.clone().upcast::<gtk4::Widget>())
        .collect();
    run_audio_visualizer_with_levels(
        visualizer_box.upcast_ref(),
        animation_targets,
        is_playing.clone(),
        move |playing| {
            let playback = if playing {
                PlaybackState::Playing
            } else {
                PlaybackState::Paused
            };
            tick_source
                .borrow_mut()
                .poll(playback, VISUALIZER_BAR_COUNT);
            tick_source.borrow().cached_levels().map(<[f32]>::to_vec)
        },
    );

    (visualizer_box, is_playing, source)
}

pub(crate) fn create_popover_visualizer(
    source: Rc<RefCell<CavaSource>>,
    is_playing: Rc<Cell<bool>>,
) -> gtk4::DrawingArea {
    let visualizer = gtk4::DrawingArea::new();
    visualizer.set_size_request(-1, POPOVER_CAVA_HEIGHT);
    visualizer.set_hexpand(true);
    visualizer.set_halign(gtk4::Align::Fill);
    visualizer.set_valign(gtk4::Align::Start);
    visualizer.set_can_target(false);
    visualizer.add_css_class("media-player-cava");

    let draw_source = source.clone();
    let draw_playing = is_playing.clone();
    visualizer.set_draw_func(move |_, context, width, height| {
        if !draw_playing.get() || width <= 0 || height <= 0 {
            return;
        }

        let Some(levels) = draw_source.borrow().levels_for(POPOVER_CAVA_BAR_COUNT) else {
            return;
        };
        let slot_width = f64::from(width) / levels.len() as f64;
        let bar_width = (slot_width * 0.72).max(1.0);
        let max_height = f64::from(height);
        context.set_source_rgba(1.0, 1.0, 1.0, 0.9);
        for (slot, level) in levels.iter().enumerate() {
            if !level.is_finite() || *level <= 0.0 {
                continue;
            }
            let bar_height = (f64::from(level.clamp(0.0, 1.0)) * max_height).max(2.0);
            let x = slot as f64 * slot_width + (slot_width - bar_width) / 2.0;
            rounded_top_bar(context, x, bar_width, bar_height.min(max_height));
            let _ = context.fill();
        }
    });

    let redraw = visualizer.clone();
    visualizer.add_tick_callback(move |_, _| {
        redraw.queue_draw();
        glib::ControlFlow::Continue
    });

    visualizer
}

fn rounded_top_bar(context: &gtk4::cairo::Context, x: f64, width: f64, height: f64) {
    let radius = (width / 2.0).min(height / 2.0).clamp(0.0, 4.0);
    context.move_to(x + radius, 0.0);
    context.line_to(x + width - radius, 0.0);
    context.arc(
        x + width - radius,
        radius,
        radius,
        -0.5 * std::f64::consts::PI,
        0.0,
    );
    context.line_to(x + width, height - radius);
    context.arc(
        x + width - radius,
        height - radius,
        radius,
        0.0,
        0.5 * std::f64::consts::PI,
    );
    context.line_to(x + radius, height);
    context.arc(
        x + radius,
        height - radius,
        radius,
        0.5 * std::f64::consts::PI,
        std::f64::consts::PI,
    );
    context.line_to(x, radius);
    context.arc(
        x + radius,
        radius,
        radius,
        std::f64::consts::PI,
        1.5 * std::f64::consts::PI,
    );
    context.close_path();
}
