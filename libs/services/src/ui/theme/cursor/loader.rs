use cursor_icon::CursorIcon;

use std::fs;

use self::png::parse_png;
use super::reader::{cursor_theme_search_paths, valid_theme_name};
<<<<<<< HEAD
use super::xcursor::parse_xcursor;
use super::CursorImage;
=======
use super::xcursor::parse_xcursor_frames;
use super::{CursorFrame, CursorImage};
>>>>>>> refs/remotes/origin/main

mod png {
    use super::CursorImage;

    pub(super) fn parse_png(bytes: &[u8], hotspot_x: u32, hotspot_y: u32) -> Option<CursorImage> {
        let surface = cairo::ImageSurface::create_from_png(&mut &bytes[..]).ok()?;
        let width = surface.width() as u32;
        let height = surface.height() as u32;
        if width == 0 || height == 0 || width > 512 || height > 512 {
            return None;
        }

        let mut surface = if surface.format() == cairo::Format::ARgb32 {
            surface
        } else {
            let converted =
                cairo::ImageSurface::create(cairo::Format::ARgb32, width as i32, height as i32)
                    .ok()?;
            {
                let context = cairo::Context::new(&converted).ok()?;
                context.set_source_surface(&surface, 0.0, 0.0).ok()?;
                context.paint().ok()?;
            }
            converted
        };

        let stride = surface.stride().max(0) as usize;
        let row_bytes = width as usize * 4;
        let data = surface.data().ok()?;
        if stride < row_bytes || data.len() < stride * height as usize {
            return None;
        }

        let mut pixels = Vec::with_capacity(row_bytes * height as usize);
        for y in 0..height as usize {
            let row = &data[y * stride..y * stride + row_bytes];
            for chunk in row.as_chunks::<4>().0 {
                let argb = u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                let a = (argb >> 24) as u8;
                let r = ((argb >> 16) & 0xff) as u8;
                let g = ((argb >> 8) & 0xff) as u8;
                let b = (argb & 0xff) as u8;
                pixels.extend_from_slice(&[b, g, r, a]);
            }
        }

        let xhot = hotspot_x.min(width.saturating_sub(1));
        let yhot = hotspot_y.min(height.saturating_sub(1));

        Some(CursorImage {
            width,
            height,
            xhot,
            yhot,
            pixels,
        })
    }
}

const MAX_INHERIT_DEPTH: usize = 8;

#[derive(Debug, Clone, Copy)]
struct CursorRenderContext {
    size: u32,
    hotspot_x: u32,
    hotspot_y: u32,
}

pub fn load_cursor_image(
    theme: &str,
    size: u32,
    hotspot_x: u32,
    hotspot_y: u32,
) -> Option<CursorImage> {
    load_cursor_icon(theme, CursorIcon::Default, size, hotspot_x, hotspot_y)
}

pub fn load_cursor_icon(
    theme: &str,
    icon: CursorIcon,
    size: u32,
    hotspot_x: u32,
    hotspot_y: u32,
) -> Option<CursorImage> {
<<<<<<< HEAD
=======
    load_cursor_frames(theme, icon, size, hotspot_x, hotspot_y)
        .into_iter()
        .next()
        .map(|frame| frame.image)
}

pub fn load_cursor_frames(
    theme: &str,
    icon: CursorIcon,
    size: u32,
    hotspot_x: u32,
    hotspot_y: u32,
) -> Vec<CursorFrame> {
>>>>>>> refs/remotes/origin/main
    let context = CursorRenderContext {
        size,
        hotspot_x,
        hotspot_y,
    };
    let theme = theme.trim();
    if !valid_theme_name(theme) {
        return Vec::new();
    }

    let mut names: Vec<&str> = vec![icon.name()];
    names.extend_from_slice(icon.alt_names());

    let mut visited = Vec::new();
    let mut queue = vec![theme.to_string()];

    while let Some(name) = queue.pop() {
        if visited.iter().any(|seen| seen == &name) {
            continue;
        }
        visited.push(name.clone());

<<<<<<< HEAD
        if let Some(image) = load_from_theme(&name, &names, &context) {
            return Some(image);
=======
        let frames = load_frames_from_theme(&name, &names, &context);
        if !frames.is_empty() {
            return frames;
>>>>>>> refs/remotes/origin/main
        }

        if visited.len() >= MAX_INHERIT_DEPTH {
            break;
        }
        for parent in read_inherits(&name) {
            queue.push(parent);
        }
    }

    Vec::new()
}

fn load_frames_from_theme(
    theme: &str,
    names: &[&str],
    context: &CursorRenderContext,
<<<<<<< HEAD
) -> Option<CursorImage> {
=======
) -> Vec<CursorFrame> {
>>>>>>> refs/remotes/origin/main
    if !valid_theme_name(theme) {
        return Vec::new();
    }
    for dir in cursor_theme_search_paths()
        .into_iter()
        .map(|base| base.join(theme).join("cursors"))
        .filter(|path| path.is_dir())
    {
        for name in names {
            let xcursor_path = dir.join(name);
            if let Ok(bytes) = fs::read(&xcursor_path) {
<<<<<<< HEAD
                if let Some(image) = parse_xcursor(&bytes, context.size) {
                    return Some(image);
=======
                let frames = parse_xcursor_frames(&bytes, context.size);
                if !frames.is_empty() {
                    return frames;
>>>>>>> refs/remotes/origin/main
                }
            }

            let png_path = dir.join(format!("{name}.png"));
            if let Ok(bytes) = fs::read(&png_path) {
                if let Some(image) = parse_png(&bytes, context.hotspot_x, context.hotspot_y) {
<<<<<<< HEAD
                    return Some(image);
=======
                    return vec![CursorFrame {
                        image,
                        delay_ms: 50,
                    }];
>>>>>>> refs/remotes/origin/main
                }
            }
        }
    }

    Vec::new()
}

fn read_inherits(theme: &str) -> Vec<String> {
    for base in cursor_theme_search_paths() {
        let path = base.join(theme).join("index.theme");
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };

        let mut in_icon_theme = false;
        let mut parents = Vec::new();
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_icon_theme = line.eq_ignore_ascii_case("[Icon Theme]");
                continue;
            }
            if !in_icon_theme {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if key.trim().eq_ignore_ascii_case("Inherits") {
                parents.extend(
                    value
                        .split(',')
                        .map(str::trim)
                        .map(|parent| parent.trim_matches('"').trim_matches('\''))
                        .filter(|parent| valid_theme_name(parent))
                        .map(str::to_string),
                );
            }
        }
        return parents;
    }

    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_theme_returns_none() {
        assert!(load_cursor_image("", 24, 0, 0).is_none());
        assert!(load_cursor_image("__babydra_no_such_theme__", 24, 0, 0).is_none());
        assert!(
            load_cursor_icon("__babydra_no_such_theme__", CursorIcon::Text, 24, 0, 0).is_none()
        );
    }

    #[test]
    fn icon_names_cover_standard_and_legacy_names() {
        assert_eq!(CursorIcon::Text.name(), "text");
        assert!(CursorIcon::Text.alt_names().contains(&"ibeam"));
        assert_eq!(CursorIcon::NwseResize.name(), "nwse-resize");
        assert!(CursorIcon::Wait.alt_names().contains(&"watch"));
    }
}
