use super::implementation::rgba_to_argb32;
use super::transform::transform_matrix;
use cairo::{Context, Format, ImageSurface, Matrix};
use services::screenshot::save_png;
use smithay::utils::{Physical, Size, Transform};
use std::path::{Path, PathBuf};

pub(super) fn raw_preview_path() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    std::env::temp_dir().join(format!(
        "babydra-screenshot-{}-{nanos}.raw",
        std::process::id()
    ))
}

fn write_raw_preview(path: &Path, rgba: &[u8]) -> bool {
    match std::fs::write(path, rgba) {
        Ok(()) => true,
        Err(err) => {
            tracing::warn!(
                "[screenshot] cannot write raw preview {}: {}",
                path.display(),
                err
            );
            false
        }
    }
}

fn spawn_editor(save_path: &Path, raw: Option<(&Path, usize, usize)>) {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            tracing::warn!("[screenshot] cannot locate compositor binary: {}", err);
            return;
        }
    };

    let mut command = std::process::Command::new(exe);
    command.arg("--screenshot-editor").arg(save_path);
    if let Some((raw_path, width, height)) = raw {
        command
            .arg(raw_path)
            .arg(width.to_string())
            .arg(height.to_string());
    }
    if let Err(err) = command.spawn() {
        tracing::warn!("[screenshot] cannot start annotation editor: {}", err);
    }
}

pub(super) fn save_and_launch_editor(
    save_path: PathBuf,
    mut rgba: Vec<u8>,
    width: usize,
    height: usize,
    transform: Transform,
) {
    let raw_path = if transform == Transform::Normal {
        let path = raw_preview_path();
        write_raw_preview(&path, &rgba).then_some(path)
    } else {
        None
    };
    if let Some(ref path) = raw_path {
        spawn_editor(&save_path, Some((path, width, height)));
    }

    rgba_to_argb32(&mut rgba);
    let raw_surface = match ImageSurface::create_for_data(
        rgba,
        Format::ARgb32,
        width as i32,
        height as i32,
        (width * 4) as i32,
    ) {
        Ok(surface) => surface,
        Err(e) => {
            tracing::warn!("[screenshot] cannot build source surface: {}", e);
            return;
        }
    };

    let surface = if transform == Transform::Normal {
        raw_surface
    } else {
        let logical =
            transform.transform_size(Size::<i32, Physical>::from((width as i32, height as i32)));
        let rotated = match ImageSurface::create(Format::ARgb32, logical.w, logical.h) {
            Ok(surface) => surface,
            Err(e) => {
                tracing::warn!("[screenshot] cannot build output surface: {}", e);
                return;
            }
        };
        {
            let Ok(cr) = Context::new(&rotated) else {
                return;
            };
            let (a, b, c, d, tx, ty) = transform_matrix(transform, width as i32, height as i32);
            cr.set_matrix(Matrix::new(a, b, c, d, tx, ty));
            if cr.set_source_surface(&raw_surface, 0.0, 0.0).is_err() {
                return;
            }
            if let Err(err) = cr.paint() {
                tracing::warn!("[screenshot] cannot composite rotated frame: {err}");
                return;
            }
        }
        rotated
    };

    tracing::debug!("[screenshot] saving to {}", save_path.display());
    if !save_png(&surface, &save_path) {
        return;
    }
    tracing::info!("[screenshot] saved {}", save_path.display());

    if raw_path.is_none() {
        spawn_editor(&save_path, None);
    }
}
