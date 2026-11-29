
pub(crate) fn interpolate(start: i32, target: i32, eased: f64) -> i32 {
    start + ((target - start) as f64 * eased) as i32
}

pub(crate) fn reveal_opacity(t: f64) -> f64 {
    ((t - 0.5) * 2.0).clamp(0.0, 1.0)
}

pub(crate) fn collapse_opacity(t: f64) -> f64 {
    (1.0 - (t - 0.5) * 2.0).clamp(0.0, 1.0)
}

pub(crate) fn child_collapse_opacity(t: f64) -> f64 {
    (1.0 - t * 2.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_hits_both_endpoints() {
        assert_eq!(interpolate(22, 300, 0.0), 22);
        assert_eq!(interpolate(22, 300, 1.0), 300);
        assert_eq!(interpolate(300, 22, 0.5), 161);
    }

    #[test]
    fn reveal_and_collapse_opacities_are_complementary() {
        for step in 0..=10 {
            let t = step as f64 / 10.0;
            assert!((reveal_opacity(t) + collapse_opacity(t) - 1.0).abs() < f64::EPSILON);
        }
    }

    #[test]
    fn child_collapse_finishes_at_half_progress() {
        assert_eq!(child_collapse_opacity(0.0), 1.0);
        assert_eq!(child_collapse_opacity(0.5), 0.0);
        assert_eq!(child_collapse_opacity(0.9), 0.0);
    }
}
