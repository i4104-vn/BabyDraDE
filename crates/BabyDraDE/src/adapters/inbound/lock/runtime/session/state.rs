use super::super::super::view::widgets::PrimaryCard;
use super::super::black_screen::BlackScreen;
use super::super::media::MediaArt;
use crate::domain::island::PlayerMetadata;
use animation::gtk::{AnimationGeneration, GpuLayerBox};
use common::constants::lock::{LOCK_FOCUS_DELAY, LOCK_IDLE_BLACK_DELAY};
use common::enums::LockView;
use gtk4::glib;
use gtk4::prelude::*;
use services::system::hardware::battery::BatteryReader;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub(in crate::adapters::inbound::lock::runtime) struct StateInner {
    pub(in crate::adapters::inbound::lock::runtime) view: LockView,
    pub(in crate::adapters::inbound::lock::runtime) player_active: bool,
    pub(in crate::adapters::inbound::lock::runtime) entry_revealed: bool,
    pub(in crate::adapters::inbound::lock::runtime) black: bool,
    pub(in crate::adapters::inbound::lock::runtime) last_activity: Instant,
    pub(in crate::adapters::inbound::lock::runtime) empty_since: Option<Instant>,
    pub(in crate::adapters::inbound::lock::runtime) metadata: PlayerMetadata,
    pub(in crate::adapters::inbound::lock::runtime) polled_raw: Option<String>,
    pub(in crate::adapters::inbound::lock::runtime) last_raw: Option<String>,
    pub(in crate::adapters::inbound::lock::runtime) last_poll_at: Instant,
    pub(in crate::adapters::inbound::lock::runtime) last_battery_at: Instant,
    pub(in crate::adapters::inbound::lock::runtime) pos_base: f64,
    pub(in crate::adapters::inbound::lock::runtime) pos_at: Instant,
    pub(in crate::adapters::inbound::lock::runtime) length_secs: f64,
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

pub(super) fn should_enter_black(idle_for: Duration, black: bool, entry_sensitive: bool) -> bool {
    !black && entry_sensitive && idle_for >= LOCK_IDLE_BLACK_DELAY
}

pub(super) fn grab_entry_focus(entry: &gtk4::PasswordEntry) {
    entry.grab_focus();
    let entry = entry.clone();
    glib::timeout_add_local_once(LOCK_FOCUS_DELAY, move || {
        entry.grab_focus();
    });
}

pub(in crate::adapters::inbound::lock::runtime) struct LockState {
    pub(in crate::adapters::inbound::lock::runtime) inner: Rc<RefCell<StateInner>>,
    pub(super) password_page: GpuLayerBox,
    pub(super) media_page: GpuLayerBox,
    pub(super) entry_layer: GpuLayerBox,
    pub(super) entry: gtk4::PasswordEntry,
    pub(in crate::adapters::inbound::lock::runtime) media_art: Rc<MediaArt>,
    pub(in crate::adapters::inbound::lock::runtime) media_title: gtk4::Label,
    pub(in crate::adapters::inbound::lock::runtime) media_artist: gtk4::Label,
    pub(in crate::adapters::inbound::lock::runtime) media_progress: gtk4::ProgressBar,
    pub(in crate::adapters::inbound::lock::runtime) media_position: gtk4::Label,
    pub(in crate::adapters::inbound::lock::runtime) media_length: gtk4::Label,
    pub(super) black_screen: GpuLayerBox,
    pub(super) black_height: i32,
    pub(in crate::adapters::inbound::lock::runtime) black_clock: gtk4::Label,
    pub(in crate::adapters::inbound::lock::runtime) black_date: gtk4::Label,
    pub(in crate::adapters::inbound::lock::runtime) black_battery_box: gtk4::Box,
    pub(in crate::adapters::inbound::lock::runtime) black_battery_area: gtk4::DrawingArea,
    pub(in crate::adapters::inbound::lock::runtime) black_battery_label: gtk4::Label,
    pub(in crate::adapters::inbound::lock::runtime) black_battery_cache:
        Rc<RefCell<Option<(u8, bool)>>>,
    pub(in crate::adapters::inbound::lock::runtime) battery_reader: RefCell<BatteryReader>,
    pub(super) view_generation: AnimationGeneration,
    pub(super) entry_generation: AnimationGeneration,
    pub(super) black_generation: AnimationGeneration,
}

impl LockState {
    pub(super) fn new(card: &PrimaryCard, black: &BlackScreen) -> Rc<Self> {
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
                last_poll_at: Instant::now(),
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

    pub(super) fn flags(&self) -> (LockView, bool, bool, bool) {
        let inner = self.inner.borrow();
        (
            inner.view,
            inner.black,
            inner.entry_revealed,
            inner.player_active,
        )
    }

    pub(super) fn alive(&self) -> bool {
        self.entry.root().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::black_screen::format_black_date;
    use super::super::super::media::progress_fraction;
    use super::should_enter_black;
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
        assert!(should_enter_black(Duration::from_secs(15), false, true));
        assert!(!should_enter_black(Duration::from_secs(14), false, true));
        assert!(!should_enter_black(Duration::from_secs(120), true, true));
        assert!(!should_enter_black(Duration::from_secs(120), false, false));
    }
}
