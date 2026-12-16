use crate::adapters::gtk::GtkGpuTarget;
use crate::domain::presets::AudioVisualizer;
use crate::domain::{AnimationSource, GpuFrame};
use common::constants::visual::animation::{
    VISUALIZER_BASE_BAR_HEIGHT, VISUALIZER_MAX_BAR_HEIGHT, VISUALIZER_MIN_BAR_HEIGHT,
};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

pub fn run_audio_visualizer(
    driver: &gtk4::Widget,
    bars: Vec<gtk4::Widget>,
    is_playing: Rc<Cell<bool>>,
) {
    run_audio_visualizer_with_levels(driver, bars, is_playing, |_| None);
}

pub fn run_audio_visualizer_with_levels<F>(
    driver: &gtk4::Widget,
    bars: Vec<gtk4::Widget>,
    is_playing: Rc<Cell<bool>>,
    levels: F,
) where
    F: Fn(bool) -> Option<Vec<f32>> + 'static,
{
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
        let playing = is_playing.get();
        let provided = levels(playing);
        if playing {
            if !was_playing.get() {
                *animations.borrow_mut() = (0..targets.borrow().len())
                    .map(|index| AudioVisualizer::new(index, now))
                    .collect();
            }
            was_playing.set(true);
            let mut targets = targets.borrow_mut();
            if let Some(levels) = provided {
                for (target, level) in targets.iter_mut().zip(levels.iter()) {
                    target.apply(&level_frame(*level));
                }
            } else {
                let animations = animations.borrow();
                for (animation, target) in animations.iter().zip(targets.iter_mut()) {
                    target.apply(&animation.frame_at(now));
                }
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

fn level_frame(level: f32) -> GpuFrame {
    let level = if level.is_finite() {
        level.clamp(0.0, 1.0) as f64
    } else {
        0.0
    };
    let height =
        VISUALIZER_MIN_BAR_HEIGHT + level * (VISUALIZER_MAX_BAR_HEIGHT - VISUALIZER_MIN_BAR_HEIGHT);
    let mut frame = GpuFrame::identity();
    frame.transform.scale_y = height / VISUALIZER_BASE_BAR_HEIGHT;
    frame
}

#[cfg(test)]
mod tests {
    use super::level_frame;

    #[test]
    fn level_frame_maps_zero_to_minimum_height() {
        assert_eq!(level_frame(0.0).transform.scale_y, 1.0);
    }

    #[test]
    fn level_frame_maps_one_to_maximum_height() {
        assert_eq!(level_frame(1.0).transform.scale_y, 9.0);
    }

    #[test]
    fn level_frame_maps_mid_level_and_clamps_out_of_range() {
        assert_eq!(level_frame(0.5).transform.scale_y, 5.0);
        assert_eq!(level_frame(-1.0).transform.scale_y, 1.0);
        assert_eq!(level_frame(2.0).transform.scale_y, 9.0);
    }

    #[test]
    fn level_frame_treats_non_finite_level_as_zero() {
        assert_eq!(level_frame(f32::NAN).transform.scale_y, 1.0);
        assert_eq!(level_frame(f32::INFINITY).transform.scale_y, 1.0);
    }
}
