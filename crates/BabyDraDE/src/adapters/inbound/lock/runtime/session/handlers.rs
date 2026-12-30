use super::state::{grab_entry_focus, should_enter_black, LockState};
use common::constants::lock::LOCK_EMPTY_INPUT_DELAY;
use common::enums::{BatteryRefreshMode, LockEntryReveal, LockView};
use gtk4::glib::Propagation;
use gtk4::prelude::*;
use std::rc::Rc;
use std::time::Instant;

fn printable_char(keyval: gtk4::gdk::Key) -> Option<char> {
    keyval.to_unicode().filter(|ch| !ch.is_control())
}

fn is_typing_key(keyval: gtk4::gdk::Key) -> bool {
    printable_char(keyval).is_some()
        || matches!(
            keyval,
            gtk4::gdk::Key::BackSpace | gtk4::gdk::Key::Return | gtk4::gdk::Key::KP_Enter
        )
}

impl LockState {
    fn insert_at_end(&self, ch: char) {
        let mut position = self.entry.text().chars().count() as i32;
        self.entry.insert_text(&ch.to_string(), &mut position);
    }

    pub(super) fn handle_key(&self, keyval: gtk4::gdk::Key) -> Propagation {
        self.touch();
        let (_, black, _, _) = self.flags();
        if black {
            self.exit_black();
        }

        let (view, _, revealed, _) = self.flags();
        let printable = printable_char(keyval);
        match view {
            LockView::Media => {
                if is_typing_key(keyval) {
                    self.show_password(LockEntryReveal::Reveal);
                    if let Some(ch) = printable {
                        self.insert_at_end(ch);
                    }
                    Propagation::Stop
                } else {
                    Propagation::Proceed
                }
            }
            LockView::Password => {
                if !revealed && is_typing_key(keyval) {
                    self.reveal_entry();
                    if let Some(ch) = printable {
                        self.insert_at_end(ch);
                    }
                    Propagation::Stop
                } else {
                    Propagation::Proceed
                }
            }
        }
    }

    pub(super) fn on_click(&self) {
        self.touch();
        let (view, black, revealed, _) = self.flags();
        if black {
            self.exit_black();
            return;
        }
        if view == LockView::Password {
            if revealed {
                grab_entry_focus(&self.entry);
            } else {
                self.reveal_entry();
            }
        }
    }

    pub(super) fn on_entry_changed(&self) {
        self.touch();
        let empty = self.entry.text().is_empty();
        let mut inner = self.inner.borrow_mut();
        if empty {
            if inner.entry_revealed && inner.empty_since.is_none() {
                inner.empty_since = Some(Instant::now());
            }
        } else {
            inner.empty_since = None;
        }
    }

    fn check_empty_input(&self) {
        let now = Instant::now();
        let (view, _, revealed, player_active) = self.flags();
        if view != LockView::Password {
            return;
        }
        if !self.entry.text().is_empty() {
            self.inner.borrow_mut().empty_since = None;
            return;
        }
        let since = {
            let mut inner = self.inner.borrow_mut();
            *inner.empty_since.get_or_insert(now)
        };
        if revealed && now.duration_since(since) >= LOCK_EMPTY_INPUT_DELAY {
            self.inner.borrow_mut().empty_since = None;
            if player_active {
                self.show_media();
            } else {
                self.hide_entry();
            }
        }
    }

    pub(super) fn tick(self: &Rc<Self>) {
        self.poll_player_if_due();
        self.sync_player();
        self.update_progress();

        let (_, black, _, _) = self.flags();
        if black {
            self.update_black_clock();
            self.refresh_battery(BatteryRefreshMode::PollIfDue);
        }

        self.check_empty_input();

        let idle_for = {
            let inner = self.inner.borrow();
            inner.last_activity.elapsed()
        };
        if should_enter_black(idle_for, black, self.entry.is_sensitive()) {
            self.enter_black();
        }
    }
}
