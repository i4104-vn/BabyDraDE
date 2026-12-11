use animation::gtk::run_audio_visualizer;
use common::constants::visual::animation::VISUALIZER_MAX_BAR_HEIGHT;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

pub fn create_visualizer() -> (gtk4::Box, Rc<Cell<bool>>) {
    let visualizer_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(2)
        .css_classes(["notch-visualizer"])
        .valign(gtk4::Align::Center)
        .build();
    visualizer_box.set_size_request(-1, VISUALIZER_MAX_BAR_HEIGHT as i32);
    visualizer_box.set_valign(gtk4::Align::Center);

    let mut bars = Vec::new();
    for _ in 0..4 {
        let bar = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        bar.add_css_class("visualizer-bar");
        bar.set_size_request(2, 2);
        bar.set_valign(gtk4::Align::Center);
        visualizer_box.append(&bar);
        bars.push(bar);
    }

    let is_playing = Rc::new(Cell::new(false));
    let animation_targets = bars
        .iter()
        .map(|bar| bar.clone().upcast::<gtk4::Widget>())
        .collect();
    run_audio_visualizer(
        visualizer_box.upcast_ref(),
        animation_targets,
        is_playing.clone(),
    );

    (visualizer_box, is_playing)
}
