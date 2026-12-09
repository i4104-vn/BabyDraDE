#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use = "a sampled transform must be presented or inspected"]
pub struct GpuTransform {
    pub translate_x: f64,
    pub translate_y: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub rotation: f64,
}

impl GpuTransform {
    pub const IDENTITY: Self = Self {
        translate_x: 0.0,
        translate_y: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
        rotation: 0.0,
    };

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

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use = "a sampled frame must be presented or inspected"]
pub struct GpuFrame {
    pub opacity: f64,
    pub transform: GpuTransform,
    pub corner_radius: f64,
    pub blur_radius: f64,
    pub revision: u64,
}

impl GpuFrame {
    #[inline]
    pub const fn identity() -> Self {
        Self {
            opacity: 1.0,
            transform: GpuTransform::IDENTITY,
            corner_radius: 0.0,
            blur_radius: 0.0,
            revision: 0,
        }
    }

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
