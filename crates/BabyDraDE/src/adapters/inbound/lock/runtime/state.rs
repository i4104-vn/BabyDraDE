use super::super::view::widgets::PrimaryCard;
use super::media::MediaArt;
use crate::adapters::inbound::preload;
use crate::adapters::outbound::island::media as player_media;
use crate::domain::island::{
    format_time, merge_transient_metadata, parse_metadata, PlayerMetadata,
};
use animation::gtk::{play, play_all, AnimationGeneration, GpuLayerBox, PlayOptions};
use animation::{
    lock_black_enter_spec, lock_black_exit_spec, lock_entry_hide_spec, lock_entry_reveal_spec,
    lock_view_to_media_spec, lock_view_to_password_spec, LOCK_MEDIA_SLOT, LOCK_PASSWORD_SLOT,
};
use common::constants::island::MEDIA_POLL_INTERVAL;
use common::constants::lock::{
    LOCK_BLACK_BATTERY_POLL_INTERVAL, LOCK_BLACK_CLOCK_OPACITY, LOCK_BLACK_TRANSITION_MS,
    LOCK_EMPTY_INPUT_DELAY, LOCK_ENTRY_REVEAL_MS, LOCK_ENTRY_SLIDE_DISTANCE, LOCK_FOCUS_DELAY,
    LOCK_IDLE_BLACK_DELAY, LOCK_STATE_TICK_INTERVAL, LOCK_VIEW_SLIDE_DISTANCE,
    LOCK_VIEW_TRANSITION_MS,
};
use common::enums::LockView;
use gtk4::glib::{self, Propagation};
use gtk4::prelude::*;
use services::system::hardware::battery::BatteryReader;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use ui_kit::drawing::draw_cairo_battery;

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
    last_battery_at: Instant,
    pos_base: f64,
    pos_at: Instant,
    length_secs: f64,
}

pub(in crate::adapters::inbound::lock) struct BlackScreen {
    pub(in crate::adapters::inbound::lock) screen: GpuLayerBox,
    pub(in crate::adapters::inbound::lock) height: i32,
    clock: gtk4::Label,
    date: gtk4::Label,
    battery_box: gtk4::Box,
    battery_area: gtk4::DrawingArea,
    battery_label: gtk4::Label,
    battery_cache: Rc<RefCell<Option<(u8, bool)>>>,
}

fn format_black_date(date: &chrono::NaiveDateTime) -> String {
    date.format("%A, %B %d, %Y").to_string()
}

fn hide_when<F>(inner: Rc<RefCell<StateInner>>, widget: gtk4::Widget, predicate: F) -> impl FnOnce()
where
    F: Fn(&StateInner) -> bool + 'static,
{
    move || {
        if predicate(&inner.borrow()) {
            widget.set_visible(false);
        }
    }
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

pub(in crate::adapters::inbound::lock) fn build_black_screen(
    cava_area: Option<gtk4::DrawingArea>,
    screen_height: i32,
) -> BlackScreen {
    let screen_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    screen_box.add_css_class("lock-black-screen");
    screen_box.set_hexpand(true);
    screen_box.set_vexpand(true);
    screen_box.set_halign(gtk4::Align::Fill);
    screen_box.set_valign(gtk4::Align::Fill);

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

    let battery_cache: Rc<RefCell<Option<(u8, bool)>>> = Rc::new(RefCell::new(None));
    let battery_area = gtk4::DrawingArea::new();
    battery_area.set_size_request(48, 28);
    battery_area.set_halign(gtk4::Align::Center);
    battery_area.set_valign(gtk4::Align::Center);
    battery_area.set_can_focus(false);
    {
        let draw_cache = battery_cache.clone();
        battery_area.set_draw_func(move |_, cr, width, height| {
            if let Some((percentage, charging)) = *draw_cache.borrow() {
                draw_cairo_battery(
                    cr,
                    width as f64,
                    height as f64,
                    u32::from(percentage),
                    charging,
                    true,
                );
            }
        });
    }

    let battery_label = gtk4::Label::new(None);
    battery_label.add_css_class("lock-black-battery");
    battery_label.set_halign(gtk4::Align::Center);
    battery_label.set_valign(gtk4::Align::Center);

    let battery_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    battery_box.set_halign(gtk4::Align::Center);
    battery_box.set_visible(false);
    battery_box.set_opacity(LOCK_BLACK_CLOCK_OPACITY);
    battery_box.append(&battery_area);
    battery_box.append(&battery_label);

    let clock = gtk4::Label::new(None);
    clock.add_css_class("lock-black-clock");
    clock.set_halign(gtk4::Align::Center);

    let date = gtk4::Label::new(None);
    date.add_css_class("lock-black-date");
    date.set_halign(gtk4::Align::Center);

    let center_column = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    center_column.set_halign(gtk4::Align::Center);
    center_column.set_valign(gtk4::Align::Center);
    center_column.set_opacity(LOCK_BLACK_CLOCK_OPACITY);
    center_column.append(&clock);
    center_column.append(&date);
    center_column.append(&battery_box);
    overlay.add_overlay(&center_column);

    screen_box.append(&overlay);

    let screen = GpuLayerBox::new(&screen_box);
    screen.set_hexpand(true);
    screen.set_vexpand(true);
    screen.set_halign(gtk4::Align::Fill);
    screen.set_valign(gtk4::Align::Fill);
    screen.set_visible(false);

    BlackScreen {
        screen,
        height: screen_height,
        clock,
        date,
        battery_box,
        battery_area,
        battery_label,
        battery_cache,
    }
}

struct LockState {
    inner: Rc<RefCell<StateInner>>,
    password_page: GpuLayerBox,
    media_page: GpuLayerBox,
    entry_layer: GpuLayerBox,
    entry: gtk4::PasswordEntry,
    media_art: Rc<MediaArt>,
    media_title: gtk4::Label,
    media_artist: gtk4::Label,
    media_progress: gtk4::ProgressBar,
    media_position: gtk4::Label,
    media_length: gtk4::Label,
    black_screen: GpuLayerBox,
    black_height: i32,
    black_clock: gtk4::Label,
    black_date: gtk4::Label,
    black_battery_box: gtk4::Box,
    black_battery_area: gtk4::DrawingArea,
    black_battery_label: gtk4::Label,
    black_battery_cache: Rc<RefCell<Option<(u8, bool)>>>,
    battery_reader: RefCell<BatteryReader>,
    view_generation: AnimationGeneration,
    entry_generation: AnimationGeneration,
    black_generation: AnimationGeneration,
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
        if reveal_entry {
            self.reveal_entry();
        }
    }

    fn show_media(&self) {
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

    fn reveal_entry(&self) {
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

    fn hide_entry(&self) {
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

    fn refresh_battery(&self, force: bool) {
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

    fn enter_black(&self) {
        let now = chrono::Local::now();
        self.black_clock.set_text(&now.format("%H:%M").to_string());
        self.black_date
            .set_text(&format_black_date(&now.naive_local()));
        self.refresh_battery(true);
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

    fn exit_black(&self) {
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
            let now = chrono::Local::now();
            self.black_clock.set_text(&now.format("%H:%M").to_string());
            self.black_date
                .set_text(&format_black_date(&now.naive_local()));
            self.refresh_battery(false);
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
