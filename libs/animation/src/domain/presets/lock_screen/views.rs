use crate::domain::{AnimationSpec, SlotId};
use common::enums::{Easing, SlideDirection};
use common::GpuProperty;
use std::time::Duration;

pub const LOCK_MEDIA_SLOT: SlotId = SlotId::new("lock-media");
pub const LOCK_PASSWORD_SLOT: SlotId = SlotId::new("lock-password");

fn slide_in_layer(
    spec: &mut AnimationSpec,
    slot: SlotId,
    direction: SlideDirection,
    distance: i32,
    duration: Duration,
) {
    let (offset_x, offset_y) = direction.offset(distance);
    spec.layer(slot)
        .set(GpuProperty::Opacity, 0.0)
        .set(GpuProperty::TranslateX, offset_x)
        .set(GpuProperty::TranslateY, offset_y)
        .animate(GpuProperty::Opacity, 1.0, duration, Easing::EaseOutCubic)
        .animate(GpuProperty::TranslateX, 0.0, duration, Easing::EaseOutCubic)
        .animate(GpuProperty::TranslateY, 0.0, duration, Easing::EaseOutCubic);
}

fn slide_out_layer(
    spec: &mut AnimationSpec,
    slot: SlotId,
    direction: SlideDirection,
    distance: i32,
    from_opacity: f64,
    duration: Duration,
) {
    let (offset_x, offset_y) = direction.offset(distance);
    spec.layer(slot)
        .set(GpuProperty::Opacity, from_opacity)
        .animate(GpuProperty::Opacity, 0.0, duration, Easing::EaseOutCubic)
        .animate(
            GpuProperty::TranslateX,
            offset_x,
            duration,
            Easing::EaseOutCubic,
        )
        .animate(
            GpuProperty::TranslateY,
            offset_y,
            duration,
            Easing::EaseOutCubic,
        );
}

#[must_use]
pub fn lock_view_to_password_spec(distance: i32, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    slide_out_layer(
        &mut spec,
        LOCK_MEDIA_SLOT,
        SlideDirection::Down,
        distance,
        1.0,
        duration,
    );
    slide_in_layer(
        &mut spec,
        LOCK_PASSWORD_SLOT,
        SlideDirection::Up,
        distance,
        duration,
    );
    spec
}

#[must_use]
pub fn lock_view_to_media_spec(distance: i32, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    slide_out_layer(
        &mut spec,
        LOCK_PASSWORD_SLOT,
        SlideDirection::Up,
        distance,
        1.0,
        duration,
    );
    slide_in_layer(
        &mut spec,
        LOCK_MEDIA_SLOT,
        SlideDirection::Down,
        distance,
        duration,
    );
    spec
}

#[must_use]
pub fn lock_entry_reveal_spec(distance: i32, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    slide_in_layer(
        &mut spec,
        SlotId::MAIN,
        SlideDirection::Up,
        distance,
        duration,
    );
    spec
}

#[must_use]
pub fn lock_entry_hide_spec(distance: i32, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    slide_out_layer(
        &mut spec,
        SlotId::MAIN,
        SlideDirection::Up,
        distance,
        1.0,
        duration,
    );
    spec
}

#[must_use]
pub fn lock_black_enter_spec(height: i32, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    slide_in_layer(
        &mut spec,
        SlotId::MAIN,
        SlideDirection::Down,
        height,
        duration,
    );
    spec
}

#[must_use]
pub fn lock_black_exit_spec(height: i32, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    slide_out_layer(
        &mut spec,
        SlotId::MAIN,
        SlideDirection::Down,
        height,
        1.0,
        duration,
    );
    spec
}

#[must_use]
pub fn lock_art_spin_spec(duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Rotation, 0.0)
        .animate(GpuProperty::Rotation, 360.0, duration, Easing::Linear);
    spec
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn view_to_password_slides_media_up_and_password_in_from_below() {
        let now = Instant::now();
        let duration = Duration::from_millis(200);
        let spec = lock_view_to_password_spec(72, duration);

        let media = spec.animator_at(LOCK_MEDIA_SLOT, now).expect("media layer");
        assert_eq!(media.frame_at(now).opacity, 1.0);
        assert_eq!(media.frame_at(now).transform.translate_y, 0.0);
        let media_end = media.frame_at(now + duration);
        assert_eq!(media_end.opacity, 0.0);
        assert_eq!(media_end.transform.translate_y, -72.0);

        let password = spec
            .animator_at(LOCK_PASSWORD_SLOT, now)
            .expect("password layer");
        assert_eq!(password.frame_at(now).opacity, 0.0);
        assert_eq!(password.frame_at(now).transform.translate_y, 72.0);
        let password_end = password.frame_at(now + duration);
        assert_eq!(password_end.opacity, 1.0);
        assert_eq!(password_end.transform.translate_y, 0.0);
    }

    #[test]
    fn view_to_media_slides_password_down_and_media_in_from_above() {
        let now = Instant::now();
        let duration = Duration::from_millis(200);
        let spec = lock_view_to_media_spec(72, duration);

        let password = spec
            .animator_at(LOCK_PASSWORD_SLOT, now)
            .expect("password layer");
        assert_eq!(
            password.frame_at(now + duration).transform.translate_y,
            72.0
        );

        let media = spec.animator_at(LOCK_MEDIA_SLOT, now).expect("media layer");
        assert_eq!(media.frame_at(now).transform.translate_y, -72.0);
        assert_eq!(media.frame_at(now + duration).transform.translate_y, 0.0);
    }

    #[test]
    fn black_enter_starts_above_and_exit_ends_above() {
        let now = Instant::now();
        let duration = Duration::from_millis(400);

        let enter = lock_black_enter_spec(1080, duration)
            .animator_at(SlotId::MAIN, now)
            .expect("main layer");
        assert_eq!(enter.frame_at(now).transform.translate_y, -1080.0);
        assert_eq!(enter.frame_at(now + duration).transform.translate_y, 0.0);
        assert_eq!(enter.frame_at(now + duration).opacity, 1.0);

        let exit = lock_black_exit_spec(1080, duration)
            .animator_at(SlotId::MAIN, now)
            .expect("main layer");
        assert_eq!(exit.frame_at(now + duration).transform.translate_y, -1080.0);
        assert_eq!(exit.frame_at(now + duration).opacity, 0.0);
    }

    #[test]
    fn entry_reveal_rises_from_below_and_hide_sinks_down() {
        let now = Instant::now();
        let duration = Duration::from_millis(180);

        let reveal = lock_entry_reveal_spec(24, duration)
            .animator_at(SlotId::MAIN, now)
            .expect("main layer");
        assert_eq!(reveal.frame_at(now).transform.translate_y, 24.0);
        assert_eq!(reveal.frame_at(now + duration).transform.translate_y, 0.0);

        let hide = lock_entry_hide_spec(24, duration)
            .animator_at(SlotId::MAIN, now)
            .expect("main layer");
        assert_eq!(hide.frame_at(now + duration).transform.translate_y, 24.0);
        assert_eq!(hide.frame_at(now + duration).opacity, 0.0);
    }

    #[test]
    fn art_spin_rotates_linearly_over_one_revolution() {
        let now = Instant::now();
        let duration = Duration::from_secs(24);
        let animator = lock_art_spin_spec(duration)
            .animator_at(SlotId::MAIN, now)
            .expect("main layer");

        assert_eq!(animator.frame_at(now).transform.rotation, 0.0);
        let halfway = animator.frame_at(now + duration / 2);
        assert!((halfway.transform.rotation - 180.0).abs() < 1e-6);
        assert_eq!(animator.frame_at(now + duration).transform.rotation, 360.0);
    }
}
