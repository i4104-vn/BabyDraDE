use crate::domain::{AnimationSource, GpuFrame};
use common::constants::visual::animation::{
    VISUALIZER_AMPLITUDE, VISUALIZER_BASELINE, VISUALIZER_BASE_BAR_HEIGHT,
    VISUALIZER_MAX_BAR_HEIGHT, VISUALIZER_MIN_BAR_HEIGHT, VISUALIZER_PRIMARY_FREQUENCY,
    VISUALIZER_PRIMARY_FREQUENCY_STEP, VISUALIZER_SECONDARY_FREQUENCY,
    VISUALIZER_SECONDARY_FREQUENCY_STEP,
};
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct AudioVisualizer {
    index: usize,
    started_at: Instant,
}

impl AudioVisualizer {
    pub fn new(index: usize, started_at: Instant) -> Self {
        Self { index, started_at }
    }
}

impl AnimationSource for AudioVisualizer {
    fn frame_at(&self, now: Instant) -> GpuFrame {
        let elapsed = now
            .checked_duration_since(self.started_at)
            .unwrap_or_default()
            .as_secs_f64();
        let index = self.index as f64;
        let primary = (elapsed
            * (VISUALIZER_PRIMARY_FREQUENCY + index * VISUALIZER_PRIMARY_FREQUENCY_STEP))
            .sin();
        let secondary = (elapsed
            * (VISUALIZER_SECONDARY_FREQUENCY - index * VISUALIZER_SECONDARY_FREQUENCY_STEP))
            .cos();
        let height = ((primary + secondary) / 2.0 * VISUALIZER_AMPLITUDE + VISUALIZER_BASELINE)
            .clamp(VISUALIZER_MIN_BAR_HEIGHT, VISUALIZER_MAX_BAR_HEIGHT);

        let mut frame = GpuFrame::identity();
        frame.transform.scale_y = height / VISUALIZER_BASE_BAR_HEIGHT;
        frame.transform.translate_y = (VISUALIZER_BASE_BAR_HEIGHT - height) / 2.0;
        frame
    }

    fn is_animating_at(&self, _now: Instant) -> bool {
        true
    }
}
