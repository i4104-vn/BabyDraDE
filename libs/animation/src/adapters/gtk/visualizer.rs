use crate::adapters::gtk::GtkGpuTarget;
use crate::domain::presets::AudioVisualizer;
use crate::domain::{AnimationSource, GpuFrame};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

pub fn run_audio_visualizer(
    driver: &gtk4::Widget,
    bars: Vec<gtk4::Widget>,
    is_playing: Rc<Cell<bool>>,
) {
    if bars.is_empty() {
        return;
    }

    let mut targets = Vec::with_capacity(bars.len());
    for bar in bars {
        targets.push(GtkGpuTarget::new(bar));
    }

    let animations = RefCell::new(Vec::<AudioVisualizer>::new());
    let was_playing = Cell::new(false);
    let targets = RefCell::new(targets);
    driver.add_tick_callback(move |_, _clock| {
        let now = Instant::now();
        if is_playing.get() {
            if !was_playing.get() {
                *animations.borrow_mut() = (0..targets.borrow().len())
                    .map(|index| AudioVisualizer::new(index, now))
                    .collect();
            }
            was_playing.set(true);
            let animations = animations.borrow();
            let mut targets = targets.borrow_mut();
            for (animation, target) in animations.iter().zip(targets.iter_mut()) {
                target.apply(&animation.frame_at(now));
            }
        } else if was_playing.replace(false) {
            animations.borrow_mut().clear();
            for target in targets.borrow_mut().iter_mut() {
                target.apply(&GpuFrame::identity());
            }
        }
        glib::ControlFlow::Continue
    });
}
