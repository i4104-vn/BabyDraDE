use super::state::{grab_entry_focus, hide_when, LockState};
use animation::gtk::{play, play_all, PlayOptions};
use animation::{
    lock_black_enter_spec, lock_black_exit_spec, lock_entry_hide_spec, lock_entry_reveal_spec,
    lock_view_to_media_spec, lock_view_to_password_spec, LOCK_MEDIA_SLOT, LOCK_PASSWORD_SLOT,
};
use common::constants::lock::{
    LOCK_BLACK_TRANSITION_MS, LOCK_ENTRY_REVEAL_MS, LOCK_ENTRY_SLIDE_DISTANCE,
    LOCK_VIEW_SLIDE_DISTANCE, LOCK_VIEW_TRANSITION_MS,
};
use common::enums::{BatteryRefreshMode, LockEntryReveal, LockView};
use gtk4::prelude::*;
use std::time::{Duration, Instant};

impl LockState {
    pub(in crate::adapters::inbound::lock::runtime) fn show_password(
        &self,
        reveal: LockEntryReveal,
    ) {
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

    pub(in crate::adapters::inbound::lock::runtime) fn show_media(&self) {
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

    pub(super) fn enter_black(&self) {
        self.update_black_clock();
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
}
