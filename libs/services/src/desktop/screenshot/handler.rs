use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const CLIPBOARD_TEMP_PATH: &str = "/tmp/babydra-screenshot-copy.png";

/// Builds a timestamped PNG path inside the Pictures/Screenshots directory.
pub fn get_screenshot_path() -> PathBuf {
    let pictures_dir = dirs::picture_dir().unwrap_or_else(|| {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        home.join("Pictures")
    });
    screenshot_path_in(&pictures_dir, &timestamp())
}

fn screenshot_path_in(pictures_root: &Path, stamp: &str) -> PathBuf {
    let dir = pictures_root.join("Screenshots");
    let _ = fs::create_dir_all(&dir);
    dir.join(format!("Screenshot_{stamp}.png"))
}

fn timestamp() -> String {
    glib::DateTime::now_local()
        .and_then(|date| date.format("%Y-%m-%d_%H-%M-%S"))
        .map(|text| text.to_string())
        .unwrap_or_default()
}

/// Writes a cairo surface to a PNG file, returning false on I/O failure.
pub fn save_png(surface: &cairo::ImageSurface, path: &Path) -> bool {
    let mut file = match File::create(path) {
        Ok(file) => file,
        Err(err) => {
            tracing::warn!("[screenshot] cannot create {}: {}", path.display(), err);
            return false;
        }
    };
    if let Err(err) = surface.write_to_png(&mut file) {
        tracing::warn!("[screenshot] cannot write PNG: {}", err);
        return false;
    }
    true
}

/// Sends a desktop notification through `notify-send`.
pub fn notify(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "BabyDra", title, body])
        .spawn();
}

/// Copies PNG bytes to the Wayland clipboard via `wl-copy`.
pub fn copy_to_clipboard(png_bytes: &[u8]) -> bool {
    let _ = fs::write(CLIPBOARD_TEMP_PATH, png_bytes);

    let mut child = match Command::new("wl-copy")
        .args(["-t", "image/png"])
        .stdin(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            tracing::warn!("[screenshot] cannot start wl-copy: {err}");
            return false;
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        if let Err(err) = stdin.write_all(png_bytes) {
            tracing::warn!("[screenshot] cannot feed wl-copy: {err}");
        }
    }
    match child.wait() {
        Ok(status) if status.success() => true,
        Ok(status) => {
            tracing::warn!("[screenshot] wl-copy exited: {status}");
            false
        }
        Err(err) => {
            tracing::warn!("[screenshot] wl-copy wait failed: {err}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_path_creates_directory_and_uses_stamp() {
        let root = tempfile::tempdir().expect("temp root");
        let path = screenshot_path_in(root.path(), "2026-11-24_10-00-00");

        assert_eq!(
            path,
            root.path()
                .join("Screenshots")
                .join("Screenshot_2026-11-24_10-00-00.png")
        );
        assert!(
            path.parent().expect("parent").is_dir(),
            "Screenshots directory should be created"
        );
    }

    #[test]
    fn timestamp_keeps_screenshot_filename_layout() {
        let stamp = timestamp();
        let bytes = stamp.as_bytes();

        assert_eq!(stamp.len(), 19, "expected YYYY-MM-DD_HH-MM-SS, got {stamp}");
        assert_eq!(&bytes[4..5], b"-");
        assert_eq!(&bytes[7..8], b"-");
        assert_eq!(&bytes[10..11], b"_");
        assert_eq!(&bytes[13..14], b"-");
        assert_eq!(&bytes[16..17], b"-");
    }

    #[test]
    fn save_png_roundtrip_preserves_surface() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("shot.png");
        let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 3, 2).expect("surface");
        {
            let cr = cairo::Context::new(&surface).expect("context");
            cr.set_source_rgb(1.0, 0.0, 0.0);
            cr.paint().expect("paint");
        }

        assert!(save_png(&surface, &path));

        let mut file = File::open(&path).expect("open png");
        let decoded = cairo::ImageSurface::create_from_png(&mut file).expect("decode png");
        assert_eq!((decoded.width(), decoded.height()), (3, 2));
    }

    #[test]
    fn save_png_returns_false_when_parent_is_missing() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("missing").join("shot.png");
        let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1).expect("surface");

        assert!(!save_png(&surface, &path));
        assert!(!path.exists());
    }
}
