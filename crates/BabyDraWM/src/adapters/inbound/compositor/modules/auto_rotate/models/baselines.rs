use crate::adapters::inbound::compositor::ports::RotationTarget;
use smithay::utils::Transform;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub(crate) struct Baselines(HashMap<String, Transform>);

impl Baselines {
    pub(crate) fn transform_for(&mut self, target: &impl RotationTarget, name: &str) -> Transform {
        *self.0.entry(name.to_owned()).or_insert_with(|| {
            target
                .configured_transform(name)
                .or_else(|| target.current_transform(name))
                .unwrap_or(Transform::Normal)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Baselines;
    use crate::adapters::inbound::compositor::ports::RotationTarget;
    use smithay::utils::Transform;

    #[derive(Default)]
    struct Target {
        configured: Option<Transform>,
        current: Option<Transform>,
    }

    impl RotationTarget for Target {
        fn output_names(&self) -> Vec<String> {
            Vec::new()
        }
        fn configured_transform(&self, _name: &str) -> Option<Transform> {
            self.configured
        }
        fn current_transform(&self, _name: &str) -> Option<Transform> {
            self.current
        }
        fn apply_transforms(&mut self, _: &[(String, Transform)], _: Transform) {}
    }

    #[test]
    fn configured_transform_wins_over_current() {
        let target = Target {
            configured: Some(Transform::Flipped),
            current: Some(Transform::_90),
        };
        let mut baselines = Baselines::default();
        assert_eq!(
            baselines.transform_for(&target, "eDP-1"),
            Transform::Flipped
        );
    }

    #[test]
    fn cached_baseline_survives_a_changed_current_transform() {
        let target = Target {
            configured: None,
            current: Some(Transform::Normal),
        };
        let mut baselines = Baselines::default();
        baselines.transform_for(&target, "eDP-1");
        let rotated = Target {
            configured: None,
            current: Some(Transform::_90),
        };
        assert_eq!(
            baselines.transform_for(&rotated, "eDP-1"),
            Transform::Normal
        );
    }
}
