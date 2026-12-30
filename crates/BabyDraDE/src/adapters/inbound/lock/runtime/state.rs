use super::super::view::widgets::PrimaryCard;
use super::black_screen::format_black_date;
use super::media::MediaArt;
use crate::domain::island::PlayerMetadata;
use animation::gtk::{AnimationGeneration, GpuLayerBox};
use common::constants::island::MEDIA_POLL_INTERVAL;
use common::constants::lock::{
    LOCK_EMPTY_INPUT_DELAY, LOCK_FOCUS_DELAY, LOCK_IDLE_BLACK_DELAY, LOCK_STATE_TICK_INTERVAL,
};
use common::enums::{BatteryRefreshMode, LockEntryReveal, LockView};
use gtk4::glib::{self, Propagation};
use gtk4::prelude::*;
use services::system::hardware::battery::BatteryReader;
use services::system::media as player_media;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub(in crate::adapters::inbound::lock) use super::black_screen::{build_black_screen, BlackScreen};

pub(super) struct StateInner {
    pub(super) view: LockView,
    pub(super) player_active: bool,
    pub(super) entry_revealed: bool,
    pub(super) black: bool,
    pub(super) last_activity: Instant,
    pub(super) empty_since: Option<Instant>,
    pub(super) metadata: PlayerMetadata,
    pub(super) polled_raw: Option<String>,
    pub(super) last_raw: Option<String>,
    pub(super) last_poll_at: Instant,
    pub(super) last_battery_at: Instant,
    pub(super) pos_base: f64,
    pub(super) pos_at: Instant,
    pub(super) length_secs: f64,
}

pub(super) fn hide_when<F>(
    inner: Rc<RefCell<StateInner>>,
    widget: gtk4::Widget,
    predicate: F,
) -> impl FnOnce()
where
    F: Fn(&StateInner) -> bool + 'static,
{
    move || {
        if predicate(&inner.borrow()) {
            widget.set_visible(false);
        }
    }
}

pub(super) fn progress_fraction(position: f64, length: f64) -> f64 {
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

pub(super) fn grab_entry_focus(entry: &gtk4::PasswordEntry) {
    entry.grab_focus();
    let entry = entry.clone();
    glib::timeout_add_local_once(LOCK_FOCUS_DELAY, move || {
        entry.grab_focus();
    });
}

pub(super) struct LockState {
    pub(super) inner: Rc<RefCell<StateInner>>,
    pub(super) password_page: GpuLayerBox,
    pub(super) media_page: GpuLayerBox,
    pub(super) entry_layer: GpuLayerBox,
    pub(super) entry: gtk4::PasswordEntry,
    pub(super) media_art: Rc<MediaArt>,
    pub(super) media_title: gtk4::Label,
    pub(super) media_artist: gtk4::Label,
    pub(super) media_progress: gtk4::ProgressBar,
    pub(super) media_position: gtk4::Label,
    pub(super) media_length: gtk4::Label,
    pub(super) black_screen: GpuLayerBox,
    pub(super) black_height: i32,
    pub(super) black_clock: gtk4::Label,
    pub(super) black_date: gtk4::Label,
    pub(super) black_battery_box: gtk4::Box,
    pub(super) black_battery_area: gtk4::DrawingArea,
    pub(super) black_battery_label: gtk4::Label,
    pub(super) black_battery_cache: Rc<RefCell<Option<(u8, bool)>>>,
    pub(super) battery_reader: RefCell<BatteryReader>,
    pub(super) view_generation: AnimationGeneration,
    pub(super) entry_generation: AnimationGeneration,
    pub(super) black_generation: AnimationGeneration,
}

impl LockState {
    fn new(card: &PrimaryCard, black: &BlackScreen) -> Rc<Self> {
        Rc::new(Self {
            inner: Rc::new(RefCell::new(StateInner {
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
                last_battery_at: Instant::now(),
                pos_base: 0.0,
                pos_at: Instant::now(),
                length_secs: 0.0,
            })),
            password_page: card.password_page.clone(),
            media_page: card.media_page.clone(),
            entry_layer: card.entry_layer.clone(),
            entry: card.entry.clone(),
            media_art: card.media_art.clone(),
            media_title: card.media_title.clone(),
            media_artist: card.media_artist.clone(),
            media_progress: card.media_progress.clone(),
            media_position: card.media_position.clone(),
            media_length: card.media_length.clone(),
            black_screen: black.screen.clone(),
            black_height: black.height,
            black_clock: black.clock.clone(),
            black_date: black.date.clone(),
            black_battery_box: black.battery_box.clone(),
            black_battery_area: black.battery_area.clone(),
            black_battery_label: black.battery_label.clone(),
            black_battery_cache: black.battery_cache.clone(),
            battery_reader: RefCell::new(BatteryReader::new()),
            view_generation: AnimationGeneration::new(),
            entry_generation: AnimationGeneration::new(),
            black_generation: AnimationGeneration::new(),
        })
    }

    pub(super) fn touch(&self) {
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

    fn tick(self: &Rc<Self>) {
        self.poll_player_if_due();
        self.sync_player();
        self.update_progress();

        let (_, black, _, _) = self.flags();
        if black {
            let now = chrono::Local::now();
            self.black_clock.set_text(&now.format("%H:%M").to_string());
            self.black_date
                .set_text(&format_black_date(&now.naive_local()));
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

    fn alive(&self) -> bool {
        self.entry.root().is_some()
    }
}

pub(in crate::adapters::inbound::lock) fn setup_lock_state(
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
            state.show_password(LockEntryReveal::Reveal);
        });
    }
    {
        let state = state.clone();
        card.media_next_btn.connect_clicked(move |_| {
            state.touch();
            player_media::control("next");
            state.show_password(LockEntryReveal::Reveal);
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
    use super::{format_black_date, progress_fraction, should_enter_black};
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
    fn black_date_includes_weekday_day_month_and_year() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 18)
            .expect("valid date")
            .and_hms_opt(9, 42, 0)
            .expect("valid time");
        assert_eq!(format_black_date(&date), "Friday, December 18, 2026");
    }

    #[test]
    fn black_screen_only_after_idle_delay_and_not_while_verifying() {
        assert!(should_enter_black(Duration::from_secs(60), false, true));
        assert!(!should_enter_black(Duration::from_secs(59), false, true));
        assert!(!should_enter_black(Duration::from_secs(120), true, true));
        assert!(!should_enter_black(Duration::from_secs(120), false, false));
    }
}
