/// An affine transform around the element center, ready for GPU composition.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use = "a sampled transform must be presented or inspected"]
pub struct GpuTransform {
    /// Horizontal translation in logical pixels.
    pub translate_x: f64,
    /// Vertical translation in logical pixels.
    pub translate_y: f64,
    /// Horizontal scale multiplier. `1.0` is the identity.
    pub scale_x: f64,
    /// Vertical scale multiplier. `1.0` is the identity.
    pub scale_y: f64,
    /// Clockwise rotation in degrees around the element center.
    pub rotation: f64,
}

impl GpuTransform {
    /// The transform that leaves the element unchanged.
    pub const IDENTITY: Self = Self {
        translate_x: 0.0,
        translate_y: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
        rotation: 0.0,
    };

    /// Returns `true` when the transform has no visible effect.
    #[inline]
    #[must_use]
    pub fn is_identity(self) -> bool {
        self == Self::IDENTITY
    }
}

impl Default for GpuTransform {
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// A complete frame of GPU-only render state for one animated element.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use = "a sampled frame must be presented or inspected"]
pub struct GpuFrame {
    /// Final compositing opacity in the `0.0..=1.0` range.
    pub opacity: f64,
    /// Affine transform applied during composition.
    pub transform: GpuTransform,
    /// Corner radius in logical pixels.
    pub corner_radius: f64,
    /// Blur radius in logical pixels.
    pub blur_radius: f64,
    /// Monotonic revision of the animator state that produced this frame.
    pub revision: u64,
}

impl GpuFrame {
    /// The frame that leaves the element visually unchanged.
    #[inline]
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            opacity: 1.0,
            transform: GpuTransform::IDENTITY,
            corner_radius: 0.0,
            blur_radius: 0.0,
            revision: 0,
        }
    }

    /// Returns `true` when the frame has no visible effect.
    #[inline]
    #[must_use]
    pub fn is_identity(self) -> bool {
        self.opacity == 1.0
            && self.transform.is_identity()
            && self.corner_radius == 0.0
            && self.blur_radius == 0.0
    }
}

impl Default for GpuFrame {
    #[inline]
    fn default() -> Self {
        Self::identity()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_frame_matches_default_transform() {
        let frame = GpuFrame::default();

        assert_eq!(frame, GpuFrame::identity());
        assert!(frame.is_identity());
        assert_eq!(frame.transform, GpuTransform::IDENTITY);
    }
}
