use crate::adapters::inbound::preload;
use crate::adapters::outbound::island::media;
use animation::gtk::{play, AnimationGeneration, GpuLayerBox, PlayOptions};
use animation::lock_art_spin_spec;
use common::constants::lock::{LOCK_ART_REVOLUTION, LOCK_MEDIA_ART_SIZE};
use common::enums::PlaybackState;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use ui_kit::drawing::crop_circle;
use ui_kit::icons::get_logo_paintable;

pub(in crate::adapters::inbound::lock) struct MediaArt {
    pub(in crate::adapters::inbound::lock) area: GpuLayerBox,
    picture: gtk4::Picture,
    fallback: Option<gtk4::gdk::Texture>,
    playing: Rc<Cell<bool>>,
    generation: AnimationGeneration,
    current_url: Rc<RefCell<String>>,
}

pub(in crate::adapters::inbound::lock) fn build_art_area() -> Rc<MediaArt> {
    let picture = gtk4::Picture::new();
    picture.set_size_request(LOCK_MEDIA_ART_SIZE, LOCK_MEDIA_ART_SIZE);
    picture.set_halign(gtk4::Align::Center);
    picture.set_valign(gtk4::Align::Center);
    picture.set_can_focus(false);
    picture.set_can_shrink(true);

    let fallback = get_logo_paintable(LOCK_MEDIA_ART_SIZE * 2);
    if let Some(texture) = &fallback {
        picture.set_paintable(Some(texture));
    }

    let disc = gtk4::Overlay::new();
    disc.add_css_class("lock-media-disc");
    disc.set_halign(gtk4::Align::Center);
    disc.set_valign(gtk4::Align::Center);
    disc.set_overflow(gtk4::Overflow::Hidden);
    disc.set_child(Some(&picture));

    let center_hole = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    center_hole.add_css_class("lock-media-disc-hole");
    center_hole.set_halign(gtk4::Align::Center);
    center_hole.set_valign(gtk4::Align::Center);
    disc.add_overlay(&center_hole);

    let area = GpuLayerBox::new(&disc);
    area.set_halign(gtk4::Align::Center);
    area.set_valign(gtk4::Align::Center);
    area.set_can_focus(false);

    Rc::new(MediaArt {
        area,
        picture,
        fallback,
        playing: Rc::new(Cell::new(false)),
        generation: AnimationGeneration::new(),
        current_url: Rc::new(RefCell::new(String::new())),
    })
}

impl MediaArt {
    pub(in crate::adapters::inbound::lock) fn set_playing(self: &Rc<Self>, state: PlaybackState) {
        let playing = matches!(state, PlaybackState::Playing);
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

    pub(in crate::adapters::inbound::lock) fn load_artwork(self: &Rc<Self>, url: &str) {
        if *self.current_url.borrow() == url {
            return;
        }
        if url.is_empty() {
            self.current_url.borrow_mut().clear();
            self.picture.set_paintable(self.fallback.as_ref());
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
                    .and_then(|values| crop_circle(&values, LOCK_MEDIA_ART_SIZE * 2));
                match &cropped {
                    Some(pixbuf) => art.picture.set_pixbuf(Some(pixbuf)),
                    None => art.picture.set_paintable(art.fallback.as_ref()),
                }
            },
        );
    }
}
