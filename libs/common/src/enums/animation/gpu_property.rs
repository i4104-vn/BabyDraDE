#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GpuProperty {
    Opacity,
    TranslateX,
    TranslateY,
    ScaleX,
    ScaleY,
    Rotation,
    CornerRadius,
    BlurRadius,
}

impl GpuProperty {
    pub const ALL: [Self; 8] = [
        Self::Opacity,
        Self::TranslateX,
        Self::TranslateY,
        Self::ScaleX,
        Self::ScaleY,
        Self::Rotation,
        Self::CornerRadius,
        Self::BlurRadius,
    ];

    #[inline]
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Opacity => 0,
            Self::TranslateX => 1,
            Self::TranslateY => 2,
            Self::ScaleX => 3,
            Self::ScaleY => 4,
            Self::Rotation => 5,
            Self::CornerRadius => 6,
            Self::BlurRadius => 7,
        }
    }

    #[inline]
    #[must_use]
    pub const fn default_value(self) -> f64 {
        match self {
            Self::Opacity | Self::ScaleX | Self::ScaleY => 1.0,
            Self::TranslateX
            | Self::TranslateY
            | Self::Rotation
            | Self::CornerRadius
            | Self::BlurRadius => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GpuProperty;

    #[test]
    fn every_channel_has_a_stable_render_slot() {
        for (slot, property) in GpuProperty::ALL.into_iter().enumerate() {
            assert_eq!(property.index(), slot);
        }
    }

    #[test]
    fn default_values_match_the_render_identity() {
        assert_eq!(GpuProperty::Opacity.default_value(), 1.0);
        assert_eq!(GpuProperty::ScaleX.default_value(), 1.0);
        assert_eq!(GpuProperty::ScaleY.default_value(), 1.0);
        assert_eq!(GpuProperty::TranslateX.default_value(), 0.0);
        assert_eq!(GpuProperty::Rotation.default_value(), 0.0);
        assert_eq!(GpuProperty::CornerRadius.default_value(), 0.0);
        assert_eq!(GpuProperty::BlurRadius.default_value(), 0.0);
    }
}
