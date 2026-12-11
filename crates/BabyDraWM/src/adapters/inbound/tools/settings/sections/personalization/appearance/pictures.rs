use services::wallpaper::{get_default_wallpaper_bytes, get_wallpaper_dir};
use std::fs;
use std::path::{Path, PathBuf};

pub(super) const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp"];

pub(super) fn is_image_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

pub(super) fn list_static_wallpapers() -> Vec<PathBuf> {
    let dir = get_wallpaper_dir();
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if is_image_file(&path) {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

pub(super) fn set_picture_from_path(pic: &gtk4::Picture, path: Option<&Path>) {
    if let Some(p) = path.filter(|p| p.exists()) {
        pic.set_file(Some(&gio::File::for_path(p)));
        return;
    }
    let cursor = std::io::Cursor::new(get_default_wallpaper_bytes());
    if let Ok(pixbuf) = gtk4::gdk_pixbuf::Pixbuf::from_read(cursor) {
        let tex = gtk4::gdk::Texture::for_pixbuf(&pixbuf);
        pic.set_paintable(Some(&tex));
    }
}

pub(super) fn set_avatar_from_path(pic: &gtk4::Picture, path: &str) {
    let p = Path::new(path);
    if !path.is_empty() && p.exists() {
        pic.set_file(Some(&gio::File::for_path(p)));
    } else {
        let logo = ui_kit::get_logo_png(42);
        if let Some(paintable) = logo.paintable() {
            pic.set_paintable(Some(&paintable));
        }
    }
}

pub(super) fn build_cover_thumbnail(path: &Path, target_w: i32, target_h: i32) -> gtk4::Picture {
    if let Ok(src) = gtk4::gdk_pixbuf::Pixbuf::from_file(path) {
        let sw = src.width() as f64;
        let sh = src.height() as f64;
        if sw > 0.0 && sh > 0.0 {
            let scale = (target_w as f64 / sw).max(target_h as f64 / sh);
            let scaled_w = (sw * scale).round().max(target_w as f64) as i32;
            let scaled_h = (sh * scale).round().max(target_h as f64) as i32;
            if let Some(scaled) =
                src.scale_simple(scaled_w, scaled_h, gtk4::gdk_pixbuf::InterpType::Bilinear)
            {
                let x = ((scaled_w - target_w) / 2).max(0);
                let y = ((scaled_h - target_h) / 2).max(0);
                let cropped = scaled.new_subpixbuf(x, y, target_w, target_h);
                let tex = gtk4::gdk::Texture::for_pixbuf(&cropped);
                return gtk4::Picture::for_paintable(&tex);
            }
        }
    }
    gtk4::Picture::for_file(&gio::File::for_path(path))
}

#[cfg(test)]
mod tests {
    use super::is_image_file;
    use std::path::PathBuf;

    #[test]
    fn accepts_known_image_extensions_case_insensitively() {
        let dir =
            std::env::temp_dir().join(format!("babydra-test-pictures-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["wallpaper.jpg", "photo.PNG", "image.webp"] {
            let path: PathBuf = dir.join(name);
            std::fs::write(&path, b"x").unwrap();
            assert!(is_image_file(&path), "{name} should be accepted");
        }
        for name in ["notes.txt", "archive.zip", "no-extension"] {
            let path: PathBuf = dir.join(name);
            std::fs::write(&path, b"x").unwrap();
            assert!(!is_image_file(&path), "{name} should be rejected");
        }
        assert!(!is_image_file(&dir.join("missing.jpg")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
