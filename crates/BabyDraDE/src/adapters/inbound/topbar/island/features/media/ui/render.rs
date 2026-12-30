use super::super::MediaFeature;
use crate::domain::island::format_time;
use common::threading;
use ui_kit::icons::{get_app_icon_pixbuf_any, get_icon_colored};

impl MediaFeature {
    pub(crate) fn update_view(&mut self) {
        let base = {
            let meta = &self.cached;
            if meta.title.is_empty() {
                if meta.artist.is_empty() {
                    "Music Player".to_string()
                } else {
                    meta.artist.clone()
                }
            } else if meta.artist.is_empty() {
                meta.title.clone()
            } else {
                format!("{} - {}", meta.artist, meta.title)
            }
        };
        let short = if base.chars().count() > 18 {
            base.chars().take(15).collect::<String>() + "..."
        } else {
            base
        };
        self.track_label.set_label(&short);

        // Playback status can toggle without changing the song, so keep the
        // play/pause icon in sync before the song-key short circuit below.
        let meta = &self.cached;
        if self.play_state.get() != Some(meta.playing) {
            if let Some(popover) = self.popover.borrow().as_ref() {
                let icon = if meta.playing { "pause" } else { "play" };
                let colored = get_icon_colored(icon, super::popover::PLAY_ICON_SIZE, "#111111");
                popover
                    .play_btn_icon
                    .set_paintable(colored.paintable().as_ref());
                popover
                    .play_btn_icon
                    .set_pixel_size(super::popover::PLAY_ICON_SIZE);
                self.play_state.set(Some(meta.playing));
            }
        }

        let song_key = format!(
            "{}|{}|{}|{}",
            meta.title, meta.artist, meta.player, meta.art_url
        );
        if song_key == self.song_key {
            return;
        }
        self.song_key = song_key;
        self.art_loaded.set(false);

        if let Some(popover) = self.popover.borrow().as_ref() {
            popover.title.set_text(if meta.title.is_empty() {
                "Unknown title"
            } else {
                &meta.title
            });
            popover.artist.set_text(if meta.artist.is_empty() {
                "Unknown artist"
            } else {
                &meta.artist
            });
            let player = if meta.player.is_empty() {
                "Music Player".to_string()
            } else {
                let mut chars = meta.player.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                    .unwrap_or_default()
            };
            popover.app_name.set_text(&player);
            if let Some(icon) = get_app_icon_pixbuf_any(&meta.player, 14) {
                popover.app_icon.set_from_pixbuf(Some(&icon));
            } else {
                popover.app_icon.set_icon_name(Some("audio-x-generic"));
                popover.app_icon.set_pixel_size(14);
            }
        }

        if !meta.art_url.is_empty()
            && (*self.current_art_url.borrow() != meta.art_url || !self.art_loaded.get())
        {
            (*self.current_art_url.borrow_mut()).clone_from(&meta.art_url);
            let url = meta.art_url.clone();
            let sender = self.art_tx.clone();
            let reader = self.reader.clone();
            let _ = threading::spawn_named("babydra-media-art-load", move || {
                if let Some(bytes) = reader.media_artwork(&url) {
                    let _ = sender.send((url, bytes));
                }
            });
        }
    }

    pub(crate) fn update_progress(&self) {
        let binding = self.popover.borrow();
        let Some(popover) = binding.as_ref() else {
            return;
        };
        let length = self.len_secs.get();
        if length <= 0.0 {
            return;
        }
        let elapsed = if self.playing_state.get() {
            self.pos_at.get().elapsed().as_secs_f64()
        } else {
            0.0
        };
        let position = (self.pos_base.get() + elapsed).min(length);
        popover
            .progress_bar
            .set_fraction((position / length).clamp(0.0, 1.0));
        popover.position_lbl.set_text(&format_time(position));
        popover.length_lbl.set_text(&format_time(length));
    }
}
