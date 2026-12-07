pub(crate) trait RotationTarget {
    fn output_names(&self) -> Vec<String>;

    fn configured_transform(&self, name: &str) -> Option<smithay::utils::Transform>;

    fn current_transform(&self, name: &str) -> Option<smithay::utils::Transform>;

    fn apply_transforms(
        &mut self,
        transforms: &[(String, smithay::utils::Transform)],
        touch: smithay::utils::Transform,
    );
}
