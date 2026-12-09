use animation::{
    fade, fade_layer, lock_enter_spec, lock_exit_spec, pop, pop_after, resize_size, resize_width,
    resize_width_pop, shake, slide_in, slide_out, AnimationSpec, LockPose, SlotId,
};
use common::constants::topbar::{
    ICON_REVEAL_ANIMATION_MS, ICON_REVEAL_BASE_DELAY_MS, ICON_REVEAL_STAGGER_MS, MOTION_EXPAND_MS,
    TRAY_COLLAPSE_DURATION_MS, TRAY_EXPAND_DURATION_MS,
};
use common::constants::visual::desktop::WALLPAPER_REVEAL_DURATION_US;
use common::{Easing, SlideDirection};
use std::time::Duration;

const POPOVER_SLIDE_DISTANCE: i32 = 15;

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

pub fn island_collapse(start_width: i32, start_height: i32) -> AnimationSpec {
    let duration = Duration::from_millis(MOTION_EXPAND_MS);
    let mut spec = resize_size(
        start_width,
        start_height,
        start_height,
        start_height,
        duration,
    );
    fade_layer(
        &mut spec,
        SlotId::CONTENT,
        1.0,
        0.0,
        Duration::ZERO,
        duration / 2,
        Easing::EaseOutCubic,
    );
    spec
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
    use std::time::Instant;

    #[test]
    fn island_collapse_reverses_island_expand() {
        let width = 180;
        let height = 30;
        let duration = Duration::from_millis(MOTION_EXPAND_MS);
        let now = Instant::now();

        let expand_main = island_expand(width, height)
            .animator_at(SlotId::MAIN, now)
            .expect("expand main layer");
        let collapse_main = island_collapse(width, height)
            .animator_at(SlotId::MAIN, now)
            .expect("collapse main layer");
        let collapse_content = island_collapse(width, height)
            .animator_at(SlotId::CONTENT, now)
            .expect("collapse content layer");

        assert_eq!(
            expand_main.frame_at(now).transform.scale_x,
            collapse_main.frame_at(now + duration).transform.scale_x,
            "collapse should end where expand starts"
        );
        assert_eq!(
            collapse_main.frame_at(now + duration).transform.scale_y,
            1.0,
            "collapse keeps height"
        );
        assert_eq!(
            collapse_main.frame_at(now + duration).opacity,
            1.0,
            "collapse keeps main opacity until hidden"
        );
        assert_eq!(
            collapse_content.frame_at(now).opacity,
            1.0,
            "content starts visible"
        );
        assert_eq!(
            collapse_content.frame_at(now + duration / 2).opacity,
            0.0,
            "content fades out in the first half"
        );
    }
}
