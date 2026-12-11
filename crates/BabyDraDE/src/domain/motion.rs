use animation::{
    fade, fade_layer, lock_enter_spec, lock_exit_spec, pop, pop_after, resize_size, resize_width,
    resize_width_pop, shake, slide_in, slide_out, AnimationSpec, LockPose, SlotId,
};
use common::constants::topbar::{
    ICON_REVEAL_ANIMATION_MS, ICON_REVEAL_BASE_DELAY_MS, ICON_REVEAL_STAGGER_MS, MOTION_EXPAND_MS,
    POPOVER_SLIDE_DISTANCE, TRAY_COLLAPSE_DURATION_MS, TRAY_EXPAND_DURATION_MS,
};
use common::constants::visual::desktop::WALLPAPER_REVEAL_DURATION_US;
use common::{Easing, SlideDirection};
use std::time::Duration;

pub fn popover_enter(duration: Duration) -> AnimationSpec {
    slide_in(SlideDirection::Down, POPOVER_SLIDE_DISTANCE, duration)
}

pub fn popover_exit(opacity: f64, duration: Duration) -> AnimationSpec {
    slide_out(
        SlideDirection::Down,
        POPOVER_SLIDE_DISTANCE,
        opacity,
        duration,
    )
}

pub fn island_expand(width: i32, height: i32) -> AnimationSpec {
    let duration = Duration::from_millis(MOTION_EXPAND_MS);
    let mut spec = resize_size(height, height, width, height, duration);
    fade_layer(
        &mut spec,
        SlotId::CONTENT,
        0.0,
        1.0,
        duration / 2,
        duration - duration / 2,
        Easing::EaseOutCubic,
    );
    spec
}

pub fn island_collapse_width(start_width: i32, start_height: i32, elapsed: Duration) -> i32 {
    let duration = Duration::from_millis(MOTION_EXPAND_MS);
    let t = (elapsed.as_secs_f64() / duration.as_secs_f64()).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    let width = start_width as f64 + (start_height - start_width) as f64 * eased;
    width.round() as i32
}

pub fn island_collapse_content_opacity(elapsed: Duration) -> f64 {
    let half = Duration::from_millis(MOTION_EXPAND_MS / 2);
    let t = (elapsed.as_secs_f64() / half.as_secs_f64()).clamp(0.0, 1.0);
    (1.0 - t).powi(3)
}

pub fn island_resize(
    from_width: i32,
    from_height: i32,
    to_width: i32,
    to_height: i32,
) -> AnimationSpec {
    resize_size(
        from_width,
        from_height,
        to_width,
        to_height,
        Duration::from_millis(MOTION_EXPAND_MS),
    )
}

pub fn tray_width_expand(from: i32, to: i32) -> AnimationSpec {
    resize_width_pop(from, to, Duration::from_millis(TRAY_EXPAND_DURATION_MS))
}

pub fn tray_width_collapse(from: i32, to: i32) -> AnimationSpec {
    resize_width(from, to, Duration::from_millis(TRAY_COLLAPSE_DURATION_MS))
}

pub fn skeleton_pop() -> AnimationSpec {
    pop(Duration::from_millis(ICON_REVEAL_ANIMATION_MS))
}

pub fn skeleton_icon_pop(index: usize) -> AnimationSpec {
    let delay =
        Duration::from_millis(ICON_REVEAL_BASE_DELAY_MS + index as u64 * ICON_REVEAL_STAGGER_MS);
    pop_after(delay, Duration::from_millis(ICON_REVEAL_ANIMATION_MS))
}

pub fn wallpaper_fade() -> AnimationSpec {
    fade(
        0.0,
        1.0,
        Duration::from_micros(WALLPAPER_REVEAL_DURATION_US as u64),
        Easing::EaseOutCubic,
    )
}

pub fn lock_enter() -> AnimationSpec {
    lock_enter_spec()
}

pub fn lock_exit(pose: LockPose) -> AnimationSpec {
    lock_exit_spec(pose)
}

pub fn lock_shake() -> AnimationSpec {
    shake()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_collapse_width_shrinks_from_pill_to_circle() {
        let duration = Duration::from_millis(MOTION_EXPAND_MS);

        assert_eq!(
            island_collapse_width(180, 30, Duration::ZERO),
            180,
            "collapse starts at the pill width"
        );
        assert_eq!(
            island_collapse_width(180, 30, duration),
            30,
            "collapse ends at the circular width (height)"
        );
        assert_eq!(
            island_collapse_width(180, 30, duration * 2),
            30,
            "width clamps at the circle once the duration elapses"
        );

        let mut previous = 180;
        for step in 0..=10 {
            let elapsed = duration * step / 10;
            let width = island_collapse_width(180, 30, elapsed);
            assert!(width <= previous, "width must shrink monotonically");
            previous = width;
        }
    }

    #[test]
    fn island_collapse_content_fades_out_in_the_first_half() {
        let duration = Duration::from_millis(MOTION_EXPAND_MS);

        assert_eq!(island_collapse_content_opacity(Duration::ZERO), 1.0);
        assert_eq!(island_collapse_content_opacity(duration / 2), 0.0);
        assert_eq!(island_collapse_content_opacity(duration), 0.0);
    }
}
