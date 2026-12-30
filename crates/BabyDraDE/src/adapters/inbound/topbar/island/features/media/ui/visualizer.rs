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
