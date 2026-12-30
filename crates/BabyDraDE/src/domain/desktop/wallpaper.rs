use common::enums::WallpaperReadiness;
use std::path::Path;

pub fn should_apply(
    readiness: WallpaperReadiness,
    current: Option<&Path>,
    next: Option<&Path>,
) -> bool {
    !matches!(readiness, WallpaperReadiness::Ready) || current != next
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn applies_the_first_wallpaper_without_a_configured_path() {
        assert!(should_apply(WallpaperReadiness::Pending, None, None));
    }

    #[test]
    fn skips_an_unchanged_wallpaper_path() {
        let path = PathBuf::from("/home/user/.babydra/wallpaper/a.png");

        assert!(!should_apply(
            WallpaperReadiness::Ready,
            Some(&path),
            Some(&path)
        ));
    }

    #[test]
    fn applies_a_changed_wallpaper_path() {
        let old = PathBuf::from("/home/user/.babydra/wallpaper/a.png");
        let new = PathBuf::from("/home/user/.babydra/wallpaper/b.png");

        assert!(should_apply(
            WallpaperReadiness::Ready,
            Some(&old),
            Some(&new)
        ));
    }
}
