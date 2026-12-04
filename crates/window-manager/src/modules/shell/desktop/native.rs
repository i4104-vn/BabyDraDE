mod drawing;
mod interaction;
mod resources;

use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};

use gtk4::gdk_pixbuf::Pixbuf;
use services::desktop::DesktopEntry;
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            element::{
                memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
                Kind,
            },
            glow::GlowRenderer,
        },
    },
    utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Transform},
};

use crate::modules::render::{buffer::render_pixels, CustomRenderElements};

const ICON_WIDTH: f64 = 90.0;
const ICON_HEIGHT: f64 = 100.0;
const ICON_SIZE: f64 = 48.0;
const GRID_PAD_X: f64 = 16.0;
const GRID_PAD_Y: f64 = 48.0;
const MENU_WIDTH: f64 = 208.0;
const MENU_ROW_HEIGHT: f64 = 30.0;
const MENU_PAD_Y: f64 = 6.0;
const DOUBLE_CLICK_INTERVAL: Duration = Duration::from_millis(450);
const ENTRY_REFRESH_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug)]
enum MenuKind {
    Entry { path: PathBuf, is_dir: bool },
    Background,
}

#[derive(Debug)]
struct DesktopMenu {
    position: Point<f64, Logical>,
    kind: MenuKind,
}

/// Holds the desktop wallpaper, icon grid, selection, and context-menu state.
pub(crate) struct DesktopOverlay {
    entries: Vec<DesktopEntry>,
    icons: Vec<Option<Pixbuf>>,
    selected: Option<usize>,
    last_click: Option<(usize, Instant)>,
    menu: Option<DesktopMenu>,
    wallpaper_path: Option<PathBuf>,
    wallpaper: Option<Pixbuf>,
    buffer: Option<MemoryRenderBuffer>,
    buffer_size: Option<(i32, i32)>,
    logical_size: (f64, f64),
    scale_key: Option<(u64, u64)>,
    dirty: bool,
    last_refresh: Instant,
    wallpaper_result_tx: Sender<Option<PathBuf>>,
    wallpaper_result_rx: Receiver<Option<PathBuf>>,
}

impl DesktopOverlay {
    pub(crate) fn new() -> Self {
        let (wallpaper_result_tx, wallpaper_result_rx) = mpsc::channel();
        let mut overlay = Self {
            entries: Vec::new(),
            icons: Vec::new(),
            selected: None,
            last_click: None,
            menu: None,
            wallpaper_path: None,
            wallpaper: None,
            buffer: None,
            buffer_size: None,
            logical_size: (1.0, 1.0),
            scale_key: None,
            dirty: true,
            last_refresh: Instant::now(),
            wallpaper_result_tx,
            wallpaper_result_rx,
        };
        overlay.refresh();
        overlay
    }

    /// Renders the desktop background and icon grid into a Smithay memory element.

    pub(crate) fn render(
        &mut self,
        renderer: &mut GlowRenderer,
        size: (i32, i32),
        scale: Scale<f64>,
    ) -> Vec<CustomRenderElements> {
        self.poll_wallpaper_result();
        self.refresh_if_needed();
        let size = (size.0.max(1), size.1.max(1));
        let scale_key = (scale.x.to_bits(), scale.y.to_bits());
        if self.scale_key != Some(scale_key) {
            self.scale_key = Some(scale_key);
            self.dirty = true;
        }
        self.logical_size = (
            size.0 as f64 / scale.x.max(f64::EPSILON),
            size.1 as f64 / scale.y.max(f64::EPSILON),
        );

        if self.buffer_size != Some(size) {
            self.buffer = Some(MemoryRenderBuffer::new(
                Fourcc::Argb8888,
                size,
                1,
                Transform::Normal,
                None,
            ));
            self.buffer_size = Some(size);
            self.dirty = true;
        }

        if self.dirty {
            let Some(pixels) =
                render_pixels(size.0, size.1, scale, (0, 0), |context| self.draw(context))
            else {
                return Vec::new();
            };
            let Some(buffer) = self.buffer.as_mut() else {
                return Vec::new();
            };
            let uploaded = {
                let mut context = buffer.render();
                context.draw(|destination| {
                    if destination.len() != pixels.len() {
                        return Err(());
                    }
                    destination.copy_from_slice(&pixels);
                    Ok(vec![Rectangle::<i32, Buffer>::from_size(
                        (size.0, size.1).into(),
                    )])
                })
            };
            if uploaded.is_err() {
                return Vec::new();
            }
            self.dirty = false;
        }

        self.buffer
            .as_ref()
            .and_then(|buffer| {
                MemoryRenderBufferRenderElement::from_buffer(
                    renderer,
                    Point::<f64, Physical>::from((0.0, 0.0)),
                    buffer,
                    None,
                    None,
                    None,
                    Kind::Unspecified,
                )
                .ok()
            })
            .map(CustomRenderElements::Memory)
            .into_iter()
            .collect()
    }
}
