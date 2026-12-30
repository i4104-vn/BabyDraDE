use super::black_screen::format_black_date;
use super::state::{grab_entry_focus, hide_when, progress_fraction, LockState};
use crate::adapters::inbound::preload;
use crate::domain::island::{format_time, merge_transient_metadata, parse_metadata};
use animation::gtk::{play, play_all, PlayOptions};
use animation::{
    lock_black_enter_spec, lock_black_exit_spec, lock_entry_hide_spec, lock_entry_reveal_spec,
    lock_view_to_media_spec, lock_view_to_password_spec, LOCK_MEDIA_SLOT, LOCK_PASSWORD_SLOT,
};
use common::constants::island::MEDIA_POLL_INTERVAL;
use common::constants::lock::{
    LOCK_BLACK_BATTERY_POLL_INTERVAL, LOCK_BLACK_TRANSITION_MS, LOCK_ENTRY_REVEAL_MS,
    LOCK_ENTRY_SLIDE_DISTANCE, LOCK_VIEW_SLIDE_DISTANCE, LOCK_VIEW_TRANSITION_MS,
};
use common::enums::{BatteryRefreshMode, LockEntryReveal, LockView};
use gtk4::prelude::*;
use services::system::media as player_media;
use std::rc::Rc;
use std::time::{Duration, Instant};

impl LockState {
    pub(super) fn show_password(&self, reveal: LockEntryReveal) {
        self.password_page.set_visible(true);
        self.inner.borrow_mut().view = LockView::Password;
        let guard = self.view_generation.begin();
        let media_page = self.media_page.clone().upcast::<gtk4::Widget>();
        let hide_media = hide_when(self.inner.clone(), media_page.clone(), |state| {
            state.view == LockView::Password
        });
        let hide_media_on_cancel = hide_when(self.inner.clone(), media_page, |state| {
            state.view == LockView::Password
        });
        play_all(
            lock_view_to_password_spec(
                LOCK_VIEW_SLIDE_DISTANCE,
                Duration::from_millis(u64::from(LOCK_VIEW_TRANSITION_MS)),
            ),
            [
                (LOCK_MEDIA_SLOT, self.media_page.clone().upcast()),
                (LOCK_PASSWORD_SLOT, self.password_page.clone().upcast()),
            ],
            PlayOptions::new()
                .cancel(guard)
                .on_complete(hide_media)
                .on_cancel(hide_media_on_cancel),
        );
        if matches!(reveal, LockEntryReveal::Reveal) {
            self.reveal_entry();
        }
    }

    pub(super) fn show_media(&self) {
        self.media_page.set_visible(true);
        self.inner.borrow_mut().view = LockView::Media;
        let guard = self.view_generation.begin();
        let password_page = self.password_page.clone().upcast::<gtk4::Widget>();
        let hide_password = hide_when(self.inner.clone(), password_page.clone(), |state| {
            state.view == LockView::Media
        });
        let hide_password_on_cancel = hide_when(self.inner.clone(), password_page, |state| {
            state.view == LockView::Media
        });
        play_all(
            lock_view_to_media_spec(
                LOCK_VIEW_SLIDE_DISTANCE,
                Duration::from_millis(u64::from(LOCK_VIEW_TRANSITION_MS)),
            ),
            [
                (LOCK_MEDIA_SLOT, self.media_page.clone().upcast()),
                (LOCK_PASSWORD_SLOT, self.password_page.clone().upcast()),
            ],
            PlayOptions::new()
                .cancel(guard)
                .on_complete(hide_password)
                .on_cancel(hide_password_on_cancel),
        );
    }

    pub(super) fn reveal_entry(&self) {
        {
            let mut inner = self.inner.borrow_mut();
            inner.entry_revealed = true;
            if self.entry.text().is_empty() && inner.empty_since.is_none() {
                inner.empty_since = Some(Instant::now());
            }
        }
        self.entry_layer.set_visible(true);
        let guard = self.entry_generation.begin();
        play(
            &self.entry_layer,
            lock_entry_reveal_spec(
                LOCK_ENTRY_SLIDE_DISTANCE,
                Duration::from_millis(u64::from(LOCK_ENTRY_REVEAL_MS)),
            ),
            PlayOptions::new().cancel(guard),
        );
        grab_entry_focus(&self.entry);
    }

    pub(super) fn hide_entry(&self) {
        {
            let mut inner = self.inner.borrow_mut();
            inner.entry_revealed = false;
            inner.empty_since = None;
        }
        let guard = self.entry_generation.begin();
        let entry_widget = self.entry_layer.clone().upcast::<gtk4::Widget>();
        let hide_entry = hide_when(self.inner.clone(), entry_widget.clone(), |state| {
            !state.entry_revealed
        });
        let hide_entry_on_cancel = hide_when(self.inner.clone(), entry_widget, |state| {
            !state.entry_revealed
        });
        play(
            &self.entry_layer,
            lock_entry_hide_spec(
                LOCK_ENTRY_SLIDE_DISTANCE,
                Duration::from_millis(u64::from(LOCK_ENTRY_REVEAL_MS)),
            ),
            PlayOptions::new()
                .cancel(guard)
                .on_complete(hide_entry)
                .on_cancel(hide_entry_on_cancel),
        );
    }

    pub(super) fn refresh_battery(&self, mode: BatteryRefreshMode) {
        let force = matches!(mode, BatteryRefreshMode::Force);
        let due = {
            let mut inner = self.inner.borrow_mut();
            if force || inner.last_battery_at.elapsed() >= LOCK_BLACK_BATTERY_POLL_INTERVAL {
                inner.last_battery_at = Instant::now();
                true
            } else {
                false
            }
        };
        if !due {
            return;
        }

        let reading = self
            .battery_reader
            .borrow_mut()
            .read()
            .map(|info| (info.capacity, info.is_charging));
        *self.black_battery_cache.borrow_mut() = reading;
        match reading {
            Some((percentage, _)) => {
                self.black_battery_label.set_text(&format!("{percentage}%"));
                self.black_battery_box.set_visible(true);
                self.black_battery_area.queue_draw();
            }
            None => self.black_battery_box.set_visible(false),
        }
    }

    pub(super) fn enter_black(&self) {
        let now = chrono::Local::now();
        self.black_clock.set_text(&now.format("%H:%M").to_string());
        self.black_date
            .set_text(&format_black_date(&now.naive_local()));
        self.refresh_battery(BatteryRefreshMode::Force);
        self.inner.borrow_mut().black = true;
        self.black_screen.set_visible(true);
        let _ = crate::adapters::outbound::protocol::set_pointer_hidden_locked(
            common::enums::PointerLockState::Locked,
        );
        let guard = self.black_generation.begin();
        play(
            &self.black_screen,
            lock_black_enter_spec(
                self.black_height,
                Duration::from_millis(u64::from(LOCK_BLACK_TRANSITION_MS)),
            ),
            PlayOptions::new().cancel(guard),
        );
    }

    pub(super) fn exit_black(&self) {
        let _ = crate::adapters::outbound::protocol::set_pointer_hidden_locked(
            common::enums::PointerLockState::Unlocked,
        );
        self.inner.borrow_mut().black = false;
        self.touch();
        let guard = self.black_generation.begin();
        let screen_widget = self.black_screen.clone().upcast::<gtk4::Widget>();
        let hide_screen = hide_when(self.inner.clone(), screen_widget.clone(), |state| {
            !state.black
        });
        let hide_screen_on_cancel =
            hide_when(self.inner.clone(), screen_widget, |state| !state.black);
        play(
            &self.black_screen,
            lock_black_exit_spec(
                self.black_height,
                Duration::from_millis(u64::from(LOCK_BLACK_TRANSITION_MS)),
            ),
            PlayOptions::new()
                .cancel(guard)
                .on_complete(hide_screen)
                .on_cancel(hide_screen_on_cancel),
        );
    }

    pub(super) fn sync_player(&self) {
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
            common::enums::PlaybackState::Playing
        } else {
            common::enums::PlaybackState::Paused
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

    pub(super) fn update_progress(&self) {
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

    pub(super) fn poll_player_if_due(self: &Rc<Self>) {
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
