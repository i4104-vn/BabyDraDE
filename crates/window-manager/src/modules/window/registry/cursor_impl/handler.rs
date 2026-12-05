use std::{collections::HashMap, time::Instant};

use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    input::pointer::CursorIcon,
    utils::{Buffer, Point, Rectangle, Transform},
};

use services::theme::cursor::{load_cursor_frames, CursorFrame, CursorImage};

use super::data::{CURSOR_HEIGHT, CURSOR_PIXELS, CURSOR_WIDTH};
use super::models::{Cursor, CursorFrameBuffer, LoadedCursor, PRELOADED_ICONS};

impl Cursor {
    pub(crate) fn new() -> Self {
        let config = services::config::load_cursor_config();
        let mut cache = HashMap::new();
        for &icon in PRELOADED_ICONS {
            if let Some(loaded) = Self::load_icon_entry(
                &config.theme,
                icon,
                config.size,
                config.hotspot_x,
                config.hotspot_y,
            ) {
                cache.insert(icon, loaded);
            }
        }

        Self {
            theme: config.theme,
            size: config.size,
            hotspot_x: config.hotspot_x,
            hotspot_y: config.hotspot_y,
            fallback: Self::upload_frames(vec![CursorFrame {
                image: Self::builtin_image(),
                delay_ms: 50,
            }]),
            cache,
            current: CursorIcon::Default,
            anim_started_at: Instant::now(),
        }
    }

<<<<<<< HEAD
=======
    fn load_icon_entry(
        theme: &str,
        icon: CursorIcon,
        size: u32,
        hotspot_x: u32,
        hotspot_y: u32,
    ) -> Option<LoadedCursor> {
        let mut frames = load_cursor_frames(theme, icon, size, hotspot_x, hotspot_y);
        if frames.is_empty() && !theme.eq_ignore_ascii_case("Adwaita") {
            frames = load_cursor_frames("Adwaita", icon, size, hotspot_x, hotspot_y);
        }
        if frames.is_empty() && matches!(icon, CursorIcon::Wait | CursorIcon::Progress) {
            frames = Self::builtin_loading_frames();
        }
        if frames.is_empty() {
            None
        } else {
            Some(Self::upload_frames(frames))
        }
    }

    fn builtin_loading_frames() -> Vec<CursorFrame> {
        let size = 24u32;
        let center = (size as f64 - 1.0) / 2.0;
        let radius = 7.5;
        let mut frames = Vec::with_capacity(8);
        for step in 0..8 {
            let mut rgba = vec![0u8; (size * size * 4) as usize];
            let head_angle = (step as f64 / 8.0) * std::f64::consts::TAU;
            for y in 0..size {
                for x in 0..size {
                    let dx = x as f64 - center;
                    let dy = y as f64 - center;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if (dist - radius).abs() <= 1.8 {
                        let angle = dy.atan2(dx).rem_euclid(std::f64::consts::TAU);
                        let diff = (head_angle - angle).rem_euclid(std::f64::consts::TAU);
                        let alpha = if diff < std::f64::consts::FRAC_PI_2 {
                            255
                        } else if diff < std::f64::consts::PI {
                            160
                        } else {
                            65
                        };
                        let idx = ((y * size + x) * 4) as usize;
                        rgba[idx] = 255;
                        rgba[idx + 1] = 255;
                        rgba[idx + 2] = 255;
                        rgba[idx + 3] = alpha;
                    }
                }
            }
            if let Some(image) = CursorImage::from_rgba(size, size, size / 2, size / 2, &rgba) {
                frames.push(CursorFrame {
                    image,
                    delay_ms: 85,
                });
            }
        }
        frames
    }

>>>>>>> refs/remotes/origin/main
    fn builtin_image() -> CursorImage {
        let mut rgba = Vec::with_capacity(CURSOR_PIXELS.len() * 4);
        for &pixel_type in CURSOR_PIXELS {
            let pixel = match pixel_type {
                1 => [0, 0, 0, 255],
                2 => [230, 248, 255, 255],
                _ => [0, 0, 0, 0],
            };
            rgba.extend_from_slice(&pixel);
        }

        CursorImage::from_rgba(CURSOR_WIDTH as u32, CURSOR_HEIGHT as u32, 0, 0, &rgba)
            .expect("built-in cursor dimensions and pixel data must match")
    }

    fn upload_frames(frames: Vec<CursorFrame>) -> LoadedCursor {
        let mut uploaded = Vec::with_capacity(frames.len());
        let mut total_delay_ms = 0u64;
        for frame in frames {
            let delay_ms = frame.delay_ms.max(16);
            total_delay_ms += u64::from(delay_ms);
            uploaded.push(Self::upload_frame(frame.image, delay_ms));
        }
        LoadedCursor {
            frames: uploaded,
            total_delay_ms,
        }
    }

    fn upload_frame(image: CursorImage, delay_ms: u32) -> CursorFrameBuffer {
        let width = image.width as i32;
        let height = image.height as i32;
        let mut buffer = MemoryRenderBuffer::new(
            Fourcc::Argb8888,
            (width, height),
            1,
            Transform::Normal,
            None,
        );
        {
            let mut context = buffer.render();
            let pixels = &image.pixels;
            let _ = context.draw(|buf| {
                if buf.len() == pixels.len() {
                    buf.copy_from_slice(pixels);
                }
                Ok::<_, ()>(vec![Rectangle::<i32, Buffer>::new(
                    (0, 0).into(),
                    (width, height).into(),
                )])
            });
        }

        CursorFrameBuffer {
            buffer,
            hotspot: Point::from((image.xhot as i32, image.yhot as i32)),
            delay_ms,
        }
    }

    fn ensure_loaded(&mut self, icon: CursorIcon) {
        if self.cache.contains_key(&icon) {
            return;
        }
        if let Some(loaded) =
            Self::load_icon_entry(&self.theme, icon, self.size, self.hotspot_x, self.hotspot_y)
        {
            self.cache.insert(icon, loaded);
        }
    }

    pub(crate) fn set_icon(&mut self, icon: CursorIcon) {
        if self.current == icon {
            return;
        }
        self.current = icon;
        self.anim_started_at = Instant::now();
        self.ensure_loaded(icon);
    }
}
