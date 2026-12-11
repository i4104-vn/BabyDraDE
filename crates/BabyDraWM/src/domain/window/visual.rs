use crate::domain::window::geometry::Rectangle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WindowVisualState {
    pub(crate) active: bool,
    pub(crate) scale_factor: f64,
    pub(crate) alpha_factor: f32,
    pub(crate) target_rect: Option<Rectangle<f64>>,
}

impl WindowVisualState {
    pub(crate) fn idle() -> Self {
        Self {
            active: false,
            scale_factor: 1.0,
            alpha_factor: 1.0,
            target_rect: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct WindowMetadata {
    pub(crate) app_id: String,
    pub(crate) title: String,
    pub(crate) app_name: String,
    pub(crate) transient: bool,
}

impl WindowMetadata {
    pub(crate) fn is_picture_in_picture(&self) -> bool {
        let title = self.title.to_lowercase();
        title.contains("picture-in-picture") || title.contains("picture in picture")
    }

    pub(crate) fn is_always_on_top_kind(&self) -> bool {
        self.transient || self.is_picture_in_picture()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata(title: &str, transient: bool) -> WindowMetadata {
        WindowMetadata {
            app_id: "chromium".to_string(),
            title: title.to_string(),
            app_name: String::new(),
            transient,
        }
    }

    #[test]
    fn picture_in_picture_titles_are_detected_case_insensitively() {
        assert!(metadata("Picture-in-picture", false).is_picture_in_picture());
        assert!(metadata("Picture-in-Picture", false).is_picture_in_picture());
        assert!(metadata("Picture in Picture", false).is_picture_in_picture());
        assert!(!metadata("YouTube - Chromium", false).is_picture_in_picture());
        assert!(!metadata("", false).is_picture_in_picture());
    }

    #[test]
    fn transient_and_pip_windows_are_always_on_top_kinds() {
        assert!(metadata("Document - LibreOffice", true).is_always_on_top_kind());
        assert!(metadata("Picture-in-picture", false).is_always_on_top_kind());
        assert!(!metadata("Terminal", false).is_always_on_top_kind());
    }
}
