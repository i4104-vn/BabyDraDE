use super::implementation::*;

fn lerp_rect(
    from: Rectangle<f64, Logical>,
    to: Rectangle<f64, Logical>,
    progress: f64,
) -> Rectangle<f64, Logical> {
    Rectangle::new(
        Point::from((
            from.loc.x + (to.loc.x - from.loc.x) * progress,
            from.loc.y + (to.loc.y - from.loc.y) * progress,
        )),
        Size::from((
            (from.size.w + (to.size.w - from.size.w) * progress).max(1.0),
            (from.size.h + (to.size.h - from.size.h) * progress).max(1.0),
        )),
    )
}

fn to_pure_rect(rect: Rectangle<f64, Logical>) -> geometry::Rectangle<f64> {
    geometry::Rectangle::new(
        geometry::Point::from((rect.loc.x, rect.loc.y)),
        geometry::Size::from((rect.size.w, rect.size.h)),
    )
}

pub(crate) fn window_animation_frame(window: &Window) -> WindowVisualState {
    let guard = lock_window_state(window);
    match &guard.animation {
        Some(WindowAnimation::Opening(tween)) => {
            let p = tween.value().clamp(0.0, 1.0);
            WindowVisualState {
                active: true,
                scale_factor: 0.85 + 0.15 * p,
                alpha_factor: p as f32,
                target_rect: None,
            }
        }
        Some(WindowAnimation::Closing(tween)) => {
            let p = tween.value().clamp(0.0, 1.0);
            WindowVisualState {
                active: true,
                scale_factor: 1.0 - 0.28 * p,
                alpha_factor: ((1.0 - p * p) as f32).max(0.0),
                target_rect: None,
            }
        }
        Some(WindowAnimation::Minimizing(tween)) => {
            let p = tween.value().clamp(0.0, 1.0);
            WindowVisualState {
                active: true,
                scale_factor: (1.0 - 0.94 * p).max(0.02),
                alpha_factor: ((1.0 - p * p) as f32).max(0.0),
                target_rect: None,
            }
        }
        Some(WindowAnimation::Restoring(tween)) => {
            let p = tween.value().clamp(0.0, 1.0);
            WindowVisualState {
                active: true,
                scale_factor: 0.25 + 0.75 * p,
                alpha_factor: p as f32,
                target_rect: None,
            }
        }
        Some(WindowAnimation::Transition { tween, geometry }) => {
            let p = tween.value().clamp(0.0, 1.0);
            WindowVisualState {
                active: true,
                scale_factor: 1.0,
                alpha_factor: 1.0,
                target_rect: Some(to_pure_rect(lerp_rect(geometry.from, geometry.to, p))),
            }
        }
        None => WindowVisualState::idle(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_rect_interpolates_between_bounds() {
        let from = Rectangle::new(Point::from((0.0, 0.0)), Size::from((1920.0, 1080.0)));
        let to = Rectangle::new(Point::from((100.0, 100.0)), Size::from((800.0, 600.0)));

        assert_eq!(lerp_rect(from, to, 0.0), from);
        assert_eq!(lerp_rect(from, to, 1.0), to);

        let mid = lerp_rect(from, to, 0.5);
        assert_eq!(mid.loc, Point::from((50.0, 50.0)));
        assert_eq!(mid.size, Size::from((1360.0, 840.0)));
    }
}
