use super::super::session::LockState;
use crate::adapters::inbound::preload;
use crate::domain::island::{format_time, merge_transient_metadata, parse_metadata};
use common::constants::island::MEDIA_POLL_INTERVAL;
use common::enums::{LockEntryReveal, LockView, PlaybackState};
use services::system::media as player_media;
use std::rc::Rc;
use std::time::Instant;

pub(in crate::adapters::inbound::lock::runtime) fn progress_fraction(
    position: f64,
    length: f64,
) -> f64 {
    if length <= 0.0 || !length.is_finite() || !position.is_finite() {
        return 0.0;
    }
    (position / length).clamp(0.0, 1.0)
}

impl LockState {
    pub(in crate::adapters::inbound::lock::runtime) fn sync_player(&self) {
        let (merged, active, was_active, view, revealed) = {
            let mut inner = self.inner.borrow_mut();
            let raw = inner.polled_raw.clone();
            if raw == inner.last_raw {
                return;
            }
            let was_active = inner.player_active;
            let view = inner.view;
            let revealed = inner.entry_revealed;
            inner.last_raw.clone_from(&raw);
            let (metadata, active) = raw.as_deref().map(parse_metadata).unwrap_or_default();
            let merged = merge_transient_metadata(&inner.metadata, metadata);
            inner.metadata = merged.clone();
            inner.player_active = active;
            if active {
                inner.pos_base = merged.position_secs;
                inner.pos_at = Instant::now();
                inner.length_secs = merged.length_secs;
            }
            (merged, active, was_active, view, revealed)
        };

        let playback = if active && merged.playing {
            PlaybackState::Playing
        } else {
            PlaybackState::Paused
        };
        self.media_art.set_playing(playback);
        self.media_art.load_artwork(&merged.art_url);
        self.media_title.set_text(if merged.title.is_empty() {
            "Unknown title"
        } else {
            &merged.title
        });
        self.media_artist.set_text(if merged.artist.is_empty() {
            "Unknown artist"
        } else {
            &merged.artist
        });

        if active && !was_active && view == LockView::Password && !revealed {
            self.show_media();
        }
        if !active && was_active && view == LockView::Media {
            self.show_password(LockEntryReveal::KeepHidden);
        }
    }

    pub(in crate::adapters::inbound::lock::runtime) fn update_progress(&self) {
        let (playing, pos_base, pos_at, length) = {
            let inner = self.inner.borrow();
            (
                inner.metadata.playing,
                inner.pos_base,
                inner.pos_at,
                inner.length_secs,
            )
        };
        if length <= 0.0 {
            self.media_progress.set_fraction(0.0);
            self.media_position.set_text("0:00");
            self.media_length.set_text("0:00");
            return;
        }
        let elapsed = if playing {
            pos_at.elapsed().as_secs_f64()
        } else {
            0.0
        };
        let position = (pos_base + elapsed).min(length);
        self.media_progress
            .set_fraction(progress_fraction(position, length));
        self.media_position.set_text(&format_time(position));
        self.media_length.set_text(&format_time(length));
    }

    pub(in crate::adapters::inbound::lock::runtime) fn poll_player_if_due(self: &Rc<Self>) {
        let now = Instant::now();
        {
            let mut inner = self.inner.borrow_mut();
            if now.duration_since(inner.last_poll_at) < MEDIA_POLL_INTERVAL {
                return;
            }
            inner.last_poll_at = now;
        }
        let state = self.clone();
        preload::spawn_preload(
            "babydra-lock-playerctl",
            player_media::metadata,
            move |raw| {
                state.inner.borrow_mut().polled_raw = raw;
                state.sync_player();
            },
        );
    }
}
