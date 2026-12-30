use super::super::polling::spawn_playerctl_polling;
use super::super::MediaFeature;
use super::visualizer::create_visualizer;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use gdk_pixbuf::prelude::*;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use ui_kit::drawing::crop_circle;

impl MediaFeature {
    pub(crate) fn build_widgets(
        reader: Arc<dyn TopbarReadPort>,
        commands: Arc<dyn TopbarCommandPort>,
    ) -> Self {
        let container = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .valign(gtk4::Align::Center)
            .halign(gtk4::Align::Fill)
            .hexpand(true)
            .css_classes(["notch-content", "active-music"])
            .build();
        let center_box = gtk4::CenterBox::builder()
            .hexpand(true)
            .valign(gtk4::Align::Center)
            .build();

        let art = gtk4::Picture::new();
        art.set_width_request(18);
        art.set_height_request(18);
        art.set_valign(gtk4::Align::Center);
        art.set_halign(gtk4::Align::Start);
        art.set_margin_start(2);
        center_box.set_start_widget(Some(&art));

        let track_label = gtk4::Label::builder()
            .label("Music Player")
            .css_classes(["notch-player-text"])
            .ellipsize(gtk4::pango::EllipsizeMode::End)
            .max_width_chars(16)
            .halign(gtk4::Align::Center)
            .valign(gtk4::Align::Center)
            .build();
        center_box.set_center_widget(Some(&track_label));

        let (visualizer, playing_state, cava_source) = create_visualizer();
        visualizer.set_halign(gtk4::Align::End);
        visualizer.set_valign(gtk4::Align::Center);
        visualizer.set_margin_end(2);
        center_box.set_end_widget(Some(&visualizer));
        container.append(&center_box);

        let (art_tx, art_rx) = tokio::sync::mpsc::unbounded_channel();

        Self {
            container,
            track_label,
            art,
            popover: RefCell::new(None),
            latest: spawn_playerctl_polling(reader.clone()),
            last_raw: None,
            cached: Default::default(),
            player_active: false,
            song_key: String::new(),
            art_loaded: Cell::new(false),
            playing_state,
            cava_source,
            play_state: Cell::new(None),
            pos_base: Cell::new(0.0),
            pos_at: Cell::new(Instant::now()),
            len_secs: Cell::new(0.0),
            art_tx,
            art_rx: Some(art_rx),
            current_art_url: Rc::new(RefCell::new(String::new())),
            reader,
            commands,
        }
    }

    pub(crate) fn start_art_receiver(&mut self, popover: super::popover::MediaPopover) {
        let Some(mut receiver) = self.art_rx.take() else {
            return;
        };
        let capsule_art = self.art.clone();
        let popover_art = popover.art_container.clone();
        let current_url = self.current_art_url.clone();
        let loaded = self.art_loaded.clone();
        glib::MainContext::default().spawn_local(async move {
            while let Some((url, bytes)) = receiver.recv().await {
                if url != *current_url.borrow() {
                    continue;
                }
                let texture = gtk4::gdk::Texture::from_bytes(&gtk4::glib::Bytes::from(&bytes)).ok();
                if let Some(circle) = crop_circle(&bytes, 18) {
                    capsule_art.set_pixbuf(Some(&circle));
                }
                if let Some(texture) = texture.as_ref() {
                    let width = texture.width();
                    let height = texture.height();
                    popover_art.set_paintable(Some(texture));
                    popover.set_artwork_dimensions(width, height);
                    loaded.set(true);
                } else {
                    let loader = gdk_pixbuf::PixbufLoader::new();
                    if loader.write(&bytes).is_ok() && loader.close().is_ok() {
                        if let Some(pixbuf) = loader.pixbuf() {
                            if capsule_art.paintable().is_none() {
                                capsule_art.set_pixbuf(Some(&pixbuf));
                            }
                            popover_art.set_pixbuf(Some(&pixbuf));
                            popover.set_artwork_dimensions(pixbuf.width(), pixbuf.height());
                            loaded.set(true);
                        }
                    }
                }
            }
        });
    }
}
