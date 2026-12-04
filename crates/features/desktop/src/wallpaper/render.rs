use gtk4::gdk;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::gio::{self, MemoryInputStream};
use gtk4::glib;
use gtk4::graphene;
use gtk4::gsk;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use services::wallpaper::get_default_wallpaper_bytes;
use std::cell::{Cell, RefCell};
use std::path::Path;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct WallpaperWidget {
        pub(super) texture: RefCell<Option<gdk::Texture>>,
        pub(super) progress: Cell<f64>,
        pub(super) center: Cell<Option<(f64, f64)>>,
        pub(super) frozen: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WallpaperWidget {
        const NAME: &'static str = "BabyDraWallpaperWidget";
        type Type = super::WallpaperWidget;
        type ParentType = gtk4::Widget;
    }

    impl ObjectImpl for WallpaperWidget {}
    impl WidgetImpl for WallpaperWidget {
        fn snapshot(&self, snapshot: &gtk4::Snapshot) {
            if self.frozen.get() {
                return;
            }

            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;
            if width <= 0.0 || height <= 0.0 {
                return;
            }

            let full_rect = graphene::Rect::new(0.0, 0.0, width, height);
            let bg_color = gdk::RGBA::new(0.02, 0.025, 0.04, 1.0);

            let texture_guard = self.texture.borrow();
            let Some(texture) = texture_guard.as_ref() else {
                snapshot.append_color(&bg_color, &full_rect);
                return;
            };

            let progress = self.progress.get();

            // Calculate cover / aspect-fill geometry
            let tex_w = texture.width() as f32;
            let tex_h = texture.height() as f32;
            let (target_w, target_h, offset_x, offset_y) = if tex_w > 0.0 && tex_h > 0.0 {
                let scale = (width / tex_w).max(height / tex_h);
                let tw = tex_w * scale;
                let th = tex_h * scale;
                let ox = (width - tw) * 0.5;
                let oy = (height - th) * 0.5;
                (tw, th, ox, oy)
            } else {
                (width, height, 0.0, 0.0)
            };
            let image_rect = graphene::Rect::new(offset_x, offset_y, target_w, target_h);

            if progress >= 1.0 {
                // Completed: zero clipping overhead, direct GPU texture blit
                snapshot.append_texture(texture, &image_rect);
                return;
            }

            // Always render dark background behind reveal
            snapshot.append_color(&bg_color, &full_rect);

            if progress <= 0.0 {
                return;
            }

            let (cx, cy) = self.center.get().unwrap_or((width as f64 * 0.5, height as f64 * 0.5));
            let cx = cx as f32;
            let cy = cy as f32;

            let max_dx = cx.max(width - cx);
            let max_dy = cy.max(height - cy);
            let max_dist = max_dx.hypot(max_dy) * 1.05;
            let current_radius = (max_dist * progress as f32).max(1.0);

            let circle_rect = graphene::Rect::new(
                cx - current_radius,
                cy - current_radius,
                current_radius * 2.0,
                current_radius * 2.0,
            );
            let corner = graphene::Size::new(current_radius, current_radius);
            let rounded_clip = gsk::RoundedRect::new(
                circle_rect,
                corner,
                corner,
                corner,
                corner,
            );

            // GPU clip node: handled directly by Vulkan/GL/GSK shader in compositor
            snapshot.push_rounded_clip(&rounded_clip);
            snapshot.append_texture(texture, &image_rect);
            snapshot.pop();
        }
    }
}

glib::wrapper! {
    pub struct WallpaperWidget(ObjectSubclass<imp::WallpaperWidget>)
        @extends gtk4::Widget,
        @implements gtk4::Buildable, gtk4::ConstraintTarget;
}

impl WallpaperWidget {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build()
    }

    pub fn set_wallpaper_texture(&self, texture: Option<gdk::Texture>) {
        self.imp().texture.replace(texture);
        self.queue_draw();
    }

    pub fn set_progress(&self, progress: f64) {
        self.imp().progress.set(progress);
        self.queue_draw();
    }

    pub fn set_center(&self, center: Option<(f64, f64)>) {
        self.imp().center.set(center);
    }

    pub fn set_frozen(&self, frozen: bool) {
        self.imp().frozen.set(frozen);
        if !frozen {
            self.queue_draw();
        }
    }
}

impl Default for WallpaperWidget {
    fn default() -> Self {
        Self::new()
    }
}

/// Loads the configured wallpaper as a GPU-ready gdk::Texture.
pub fn load_wallpaper_texture(path: Option<&Path>) -> Option<gdk::Texture> {
    if let Some(p) = path {
        if p.exists() {
            let file = gio::File::for_path(p);
            if let Ok(texture) = gdk::Texture::from_file(&file) {
                return Some(texture);
            }

            // Fallback for svg/pixbuf
            if let Ok(pb) = Pixbuf::from_file(p) {
                return Some(gdk::Texture::for_pixbuf(&pb));
            }
        }
    }

    let wallpaper_bytes = get_default_wallpaper_bytes();
    let bytes = glib::Bytes::from(wallpaper_bytes);
    let stream = MemoryInputStream::from_bytes(&bytes);
    if let Ok(pb) = Pixbuf::from_stream(&stream, gio::Cancellable::NONE) {
        return Some(gdk::Texture::for_pixbuf(&pb));
    }

    None
}
