use super::imp;
use gtk4::gdk;
use gtk4::gdk_pixbuf::PixbufLoader;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;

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

    pub fn prepare_reveal(&self, texture: Option<gdk::Texture>, center: Option<(f64, f64)>) {
        let imp = self.imp();
        imp.texture.replace(texture);
        imp.center.set(center);
        imp.progress.set(0.0);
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

pub fn load_wallpaper_texture(bytes: &[u8]) -> Option<gdk::Texture> {
    let loader = PixbufLoader::new();
    loader.write(bytes).ok()?;
    loader.close().ok()?;
    loader
        .pixbuf()
        .map(|pixbuf| gdk::Texture::for_pixbuf(&pixbuf))
}
