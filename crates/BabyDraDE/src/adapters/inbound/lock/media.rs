use crate::adapters::inbound::preload;
use crate::adapters::outbound::island::media;
use animation::gtk::{play, AnimationGeneration, PlayOptions};
use animation::lock_art_spin_spec;
use common::constants::lock::{LOCK_ART_REVOLUTION, LOCK_AVATAR_SIZE};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use ui_kit::drawing::crop_circle;
use ui_kit::icons::get_logo_paintable;

pub(super) struct MediaArt {
    pub(super) area: gtk4::Picture,
    fallback: Option<gtk4::gdk::Texture>,
    playing: Rc<Cell<bool>>,
    generation: AnimationGeneration,
    current_url: Rc<RefCell<String>>,
}

pub(super) fn build_art_area() -> Rc<MediaArt> {
    let area = gtk4::Picture::new();
    area.set_size_request(LOCK_AVATAR_SIZE, LOCK_AVATAR_SIZE);
    area.set_halign(gtk4::Align::Center);
    area.set_valign(gtk4::Align::Center);
    area.set_can_focus(false);
    area.set_can_shrink(true);

    let fallback = get_logo_paintable(LOCK_AVATAR_SIZE * 2);
    if let Some(texture) = &fallback {
        area.set_paintable(Some(texture));
    }

    Rc::new(MediaArt {
        area,
        fallback,
        playing: Rc::new(Cell::new(false)),
        generation: AnimationGeneration::new(),
        current_url: Rc::new(RefCell::new(String::new())),
    })
}

impl MediaArt {
    pub(super) fn set_playing(self: &Rc<Self>, playing: bool) {
        if self.playing.get() == playing {
            return;
        }
        self.playing.set(playing);
        if playing {
            self.start_spin();
        } else {
            self.generation.begin();
        }
    }

    fn start_spin(self: &Rc<Self>) {
        if !self.playing.get() {
            return;
        }
        let guard = self.generation.begin();
        let art = self.clone();
        play(
            &self.area,
            lock_art_spin_spec(LOCK_ART_REVOLUTION),
            PlayOptions::new().cancel(guard).on_complete(move || {
                if art.playing.get() {
                    art.start_spin();
                }
            }),
        );
    }

    pub(super) fn load_artwork(self: &Rc<Self>, url: &str) {
        if *self.current_url.borrow() == url {
            return;
        }
        if url.is_empty() {
            self.current_url.borrow_mut().clear();
            self.area.set_paintable(self.fallback.as_ref());
            return;
        }
        *self.current_url.borrow_mut() = url.to_string();

        let art = self.clone();
        let url = url.to_string();
        preload::spawn_preload(
            "babydra-lock-media-art",
            move || (url.clone(), media::artwork(&url)),
            move |(loaded_url, bytes)| {
                if *art.current_url.borrow() != loaded_url {
                    return;
                }
                let cropped = bytes
                    .filter(|values| !values.is_empty())
                    .and_then(|values| crop_circle(&values, LOCK_AVATAR_SIZE * 2));
                match &cropped {
                    Some(pixbuf) => art.area.set_pixbuf(Some(pixbuf)),
                    None => art.area.set_paintable(art.fallback.as_ref()),
                }
            },
        );
    }
}
