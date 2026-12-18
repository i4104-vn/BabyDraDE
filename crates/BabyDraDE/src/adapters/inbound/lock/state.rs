use super::media::MediaArt;
use super::widgets::PrimaryCard;
use crate::adapters::inbound::preload;
use crate::adapters::outbound::island::media as player_media;
use crate::domain::island::{
    format_time, merge_transient_metadata, parse_metadata, PlayerMetadata,
};
use common::constants::island::MEDIA_POLL_INTERVAL;
use common::constants::lock::{
    LOCK_BLACK_CLOCK_OPACITY, LOCK_BLACK_TRANSITION_MS, LOCK_EMPTY_INPUT_DELAY, LOCK_FOCUS_DELAY,
    LOCK_IDLE_BLACK_DELAY, LOCK_STATE_TICK_INTERVAL,
};
use gtk4::glib::{self, Propagation};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum LockView {
    Media,
    Password,
}

struct StateInner {
    view: LockView,
    player_active: bool,
    entry_revealed: bool,
    black: bool,
    last_activity: Instant,
    empty_since: Option<Instant>,
    metadata: PlayerMetadata,
    polled_raw: Option<String>,
    last_raw: Option<String>,
    last_poll_at: Instant,
    pos_base: f64,
    pos_at: Instant,
    length_secs: f64,
}

pub(super) struct BlackScreen {
    pub(super) revealer: gtk4::Revealer,
    clock: gtk4::Label,
}

fn progress_fraction(position: f64, length: f64) -> f64 {
    if length <= 0.0 || !length.is_finite() || !position.is_finite() {
        return 0.0;
    }
    (position / length).clamp(0.0, 1.0)
}

fn should_enter_black(idle_for: Duration, black: bool, entry_sensitive: bool) -> bool {
    !black && entry_sensitive && idle_for >= LOCK_IDLE_BLACK_DELAY
}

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

fn grab_entry_focus(entry: &gtk4::PasswordEntry) {
    entry.grab_focus();
    let entry = entry.clone();
    glib::timeout_add_local_once(LOCK_FOCUS_DELAY, move || {
        entry.grab_focus();
    });
}

pub(super) fn build_black_screen(cava_area: Option<gtk4::DrawingArea>) -> BlackScreen {
    let revealer = gtk4::Revealer::new();
    revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    revealer.set_transition_duration(LOCK_BLACK_TRANSITION_MS);
    revealer.set_reveal_child(false);
    revealer.set_hexpand(true);
    revealer.set_vexpand(true);
    revealer.set_halign(gtk4::Align::Fill);
    revealer.set_valign(gtk4::Align::Fill);

    let screen_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    screen_box.add_css_class("lock-black-screen");
    screen_box.set_hexpand(true);
    screen_box.set_vexpand(true);

    let overlay = gtk4::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);
    let overlay_base = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    overlay_base.set_hexpand(true);
    overlay_base.set_vexpand(true);
    overlay.set_child(Some(&overlay_base));

    if let Some(cava_area) = cava_area {
        overlay.add_overlay(&cava_area);
    }

    let clock = gtk4::Label::new(None);
    clock.add_css_class("lock-black-clock");
    clock.set_halign(gtk4::Align::Center);
    clock.set_valign(gtk4::Align::Center);
    clock.set_hexpand(true);
    clock.set_vexpand(true);
    clock.set_opacity(LOCK_BLACK_CLOCK_OPACITY);
    overlay.add_overlay(&clock);

    screen_box.append(&overlay);
    revealer.set_child(Some(&screen_box));

    BlackScreen { revealer, clock }
}

struct LockState {
    inner: RefCell<StateInner>,
    stack: gtk4::Stack,
    entry_revealer: gtk4::Revealer,
    entry: gtk4::PasswordEntry,
    media_art: Rc<MediaArt>,
    media_title: gtk4::Label,
    media_artist: gtk4::Label,
    media_progress: gtk4::ProgressBar,
    media_position: gtk4::Label,
    media_length: gtk4::Label,
    black_revealer: gtk4::Revealer,
    black_clock: gtk4::Label,
}

impl LockState {
    fn new(card: &PrimaryCard, black: &BlackScreen) -> Rc<Self> {
        Rc::new(Self {
            inner: RefCell::new(StateInner {
                view: LockView::Password,
                player_active: false,
                entry_revealed: false,
                black: false,
                last_activity: Instant::now(),
                empty_since: None,
                metadata: PlayerMetadata::default(),
                polled_raw: None,
                last_raw: None,
                last_poll_at: Instant::now()
                    .checked_sub(MEDIA_POLL_INTERVAL)
                    .unwrap_or_else(Instant::now),
                pos_base: 0.0,
                pos_at: Instant::now(),
                length_secs: 0.0,
            }),
            stack: card.stack.clone(),
            entry_revealer: card.entry_revealer.clone(),
            entry: card.entry.clone(),
            media_art: card.media_art.clone(),
            media_title: card.media_title.clone(),
            media_artist: card.media_artist.clone(),
            media_progress: card.media_progress.clone(),
            media_position: card.media_position.clone(),
            media_length: card.media_length.clone(),
            black_revealer: black.revealer.clone(),
            black_clock: black.clock.clone(),
        })
    }

    fn touch(&self) {
        self.inner.borrow_mut().last_activity = Instant::now();
    }

    fn flags(&self) -> (LockView, bool, bool, bool) {
        let inner = self.inner.borrow();
        (
            inner.view,
            inner.black,
            inner.entry_revealed,
            inner.player_active,
        )
    }

    fn show_password(&self, reveal_entry: bool) {
        self.stack
            .set_visible_child_full("password", gtk4::StackTransitionType::SlideUp);
        self.inner.borrow_mut().view = LockView::Password;
        if reveal_entry {
            self.reveal_entry();
        }
    }

    fn show_media(&self) {
        self.stack
            .set_visible_child_full("media", gtk4::StackTransitionType::SlideDown);
        self.inner.borrow_mut().view = LockView::Media;
    }

    fn reveal_entry(&self) {
        {
            let mut inner = self.inner.borrow_mut();
            if !inner.entry_revealed {
                inner.entry_revealed = true;
            }
            if self.entry.text().is_empty() && inner.empty_since.is_none() {
                inner.empty_since = Some(Instant::now());
            }
        }
        self.entry_revealer.set_reveal_child(true);
        grab_entry_focus(&self.entry);
    }

    fn hide_entry(&self) {
        {
            let mut inner = self.inner.borrow_mut();
            inner.entry_revealed = false;
            inner.empty_since = None;
        }
        self.entry_revealer.set_reveal_child(false);
    }

    fn enter_black(&self) {
        self.black_clock
            .set_text(&chrono::Local::now().format("%H:%M").to_string());
        self.black_revealer
            .set_transition_type(gtk4::RevealerTransitionType::SlideDown);
        self.black_revealer.set_reveal_child(true);
        self.inner.borrow_mut().black = true;
    }

    fn exit_black(&self) {
        self.black_revealer
            .set_transition_type(gtk4::RevealerTransitionType::SlideUp);
        self.black_revealer.set_reveal_child(false);
        self.inner.borrow_mut().black = false;
        self.touch();
    }

    fn insert_at_end(&self, ch: char) {
        let mut position = self.entry.text().chars().count() as i32;
        self.entry.insert_text(&ch.to_string(), &mut position);
    }

    fn handle_key(&self, keyval: gtk4::gdk::Key) -> Propagation {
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
                    self.show_password(true);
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

    fn on_click(&self) {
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

    fn on_entry_changed(&self) {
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

    fn sync_player(&self) {
        let (merged, active, was_active, view, revealed) = {
            let mut inner = self.inner.borrow_mut();
            let raw = inner.polled_raw.clone();
            if raw == inner.last_raw {
                return;
            }
            let was_active = inner.player_active;
            let view = inner.view;
            let revealed = inner.entry_revealed;
            inner.last_raw = raw.clone();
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

        self.media_art.set_playing(active && merged.playing);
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
            self.show_password(false);
        }
    }

    fn update_progress(&self) {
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

    fn check_empty_input(&self) {
        let now = Instant::now();
        let (view, revealed, _, player_active) = self.flags();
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

    fn poll_player_if_due(self: &Rc<Self>) {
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

    fn tick(self: &Rc<Self>) {
        self.poll_player_if_due();
        self.sync_player();
        self.update_progress();

        let (_, black, _, _) = self.flags();
        if black {
            self.black_clock
                .set_text(&chrono::Local::now().format("%H:%M").to_string());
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

    fn alive(&self) -> bool {
        self.entry.root().is_some()
    }
}

pub(super) fn setup_lock_state(
    window: &gtk4::ApplicationWindow,
    card: &PrimaryCard,
    black: &BlackScreen,
) {
    let state = LockState::new(card, black);
    state.tick();

    {
        let state = state.clone();
        card.media_prev_btn.connect_clicked(move |_| {
            state.touch();
            player_media::control("previous");
            state.show_password(true);
        });
    }
    {
        let state = state.clone();
        card.media_next_btn.connect_clicked(move |_| {
            state.touch();
            player_media::control("next");
            state.show_password(true);
        });
    }

    {
        let state = state.clone();
        card.entry
            .connect_changed(move |_| state.on_entry_changed());
    }

    let keys = gtk4::EventControllerKey::new();
    keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
    {
        let state = state.clone();
        keys.connect_key_pressed(move |_, keyval, _, _| state.handle_key(keyval));
    }
    window.add_controller(keys);

    let click = gtk4::GestureClick::new();
    {
        let state = state.clone();
        click.connect_pressed(move |_, _, _, _| state.on_click());
    }
    window.add_controller(click);

    glib::timeout_add_local(LOCK_STATE_TICK_INTERVAL, move || {
        if state.alive() {
            state.tick();
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{progress_fraction, should_enter_black};
    use std::time::Duration;

    #[test]
    fn progress_fraction_clamps_to_track_range() {
        assert_eq!(progress_fraction(0.0, 100.0), 0.0);
        assert_eq!(progress_fraction(50.0, 100.0), 0.5);
        assert_eq!(progress_fraction(150.0, 100.0), 1.0);
        assert_eq!(progress_fraction(10.0, 0.0), 0.0);
        assert_eq!(progress_fraction(-5.0, 100.0), 0.0);
        assert_eq!(progress_fraction(f64::NAN, 100.0), 0.0);
    }

    #[test]
    fn black_screen_only_after_idle_delay_and_not_while_verifying() {
        assert!(should_enter_black(Duration::from_secs(60), false, true));
        assert!(!should_enter_black(Duration::from_secs(59), false, true));
        assert!(!should_enter_black(Duration::from_secs(120), true, true));
        assert!(!should_enter_black(Duration::from_secs(120), false, false));
    }
}
