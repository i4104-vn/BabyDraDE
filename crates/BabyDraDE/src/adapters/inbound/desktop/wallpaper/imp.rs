use super::render;
use common::constants::visual::desktop::WALLPAPER_WIDGET_NAME;
use gtk4::gdk;
use gtk4::glib;
use gtk4::graphene;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::{Cell, RefCell};

#[derive(Default)]
pub struct WallpaperWidget {
    pub(super) texture: RefCell<Option<gdk::Texture>>,
    pub(super) frozen: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for WallpaperWidget {
    const NAME: &'static str = WALLPAPER_WIDGET_NAME;
    type Type = render::WallpaperWidget;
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

        snapshot.append_texture(texture, &image_rect);
    }
}
