use std::time::{Duration, Instant};

use cairo::Context;
use chrono::{Datelike, NaiveDate};
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            element::{
                memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
                Kind,
            },
            glow::GlowRenderer,
        },
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale, Transform},
};

use crate::modules::render::{buffer::render_pixels, CustomRenderElements};

use super::{actions, calendar, drawing};

pub(super) const BAR_MARGIN_X: f64 = 8.0;
pub(super) const BAR_MARGIN_Y: f64 = 8.0;
pub(super) const BAR_HEIGHT: f64 = 36.0;
pub(super) const PILL_RADIUS: f64 = 18.0;
pub(super) const POPOVER_TOP: f64 = 52.0;
pub(super) const POPOVER_WIDTH: f64 = 248.0;
pub(super) const ROW_HEIGHT: f64 = 36.0;
pub(super) const CALENDAR_WIDTH: f64 = 280.0;
pub(super) const CALENDAR_HEIGHT: f64 = 306.0;
pub(super) const TRAY_BUTTON_WIDTH: f64 = 52.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Popover {
    Closed,
    QuickSettings,
    Settings,
    Tray,
    Island,
    Clipboard,
    Calendar,
    Power,
}

/// Stores compositor-rendered topbar state, status values, and popover interactions.
pub(crate) struct TopbarOverlay {
    pub(super) buffer: Option<MemoryRenderBuffer>,
    pub(super) buffer_size: Option<(i32, i32)>,
    pub(super) logical_width: f64,
    pub(super) cache_key: Option<String>,
    pub(super) popover: Popover,
    pub(super) last_refresh: Option<Instant>,
    pub(super) clock: String,
    pub(super) calendar_month: NaiveDate,
    pub(super) selected_date: NaiveDate,
    pub(super) clipboard_entries: Vec<services::system::clipboard::ClipboardEntry>,
    pub(super) ime_state: Option<
        crate::modules::shell::topbar::island::features::system::ime::service::ImeSnapshot,
    >,
    pub(super) ime_notice: Option<(String, Instant)>,
    pub(super) ime_last_poll: Option<Instant>,
    pub(super) media: String,
    pub(super) network: String,
    pub(super) wifi_enabled: bool,
    pub(super) bluetooth_enabled: Option<bool>,
    pub(super) brightness: Option<u8>,
    pub(super) volume: u8,
    pub(super) muted: bool,
    pub(super) battery: Option<u8>,
    pub(super) vpn_active: bool,
    pub(super) vpn_connections: Vec<services::system::vpn::VpnConnection>,
    pub(super) tray_items: Vec<services::tray::TrayItem>,
}

impl Default for TopbarOverlay {
    fn default() -> Self {
        Self::new()
    }
}

impl TopbarOverlay {
    /// Starts tray discovery and creates an initially closed topbar overlay.
    pub(crate) fn new() -> Self {
        services::tray::start_tray_host();
        let today = chrono::Local::now().date_naive();
        let calendar_month = today.with_day(1).unwrap_or(today);
        Self {
            buffer: None,
            buffer_size: None,
            logical_width: 1.0,
            cache_key: None,
            popover: Popover::Closed,
            last_refresh: None,
            clock: String::new(),
            calendar_month,
            selected_date: today,
            clipboard_entries: Vec::new(),
            ime_state: None,
            ime_notice: None,
            ime_last_poll: None,
            media: String::new(),
            network: String::from("Offline"),
            wifi_enabled: false,
            bluetooth_enabled: None,
            brightness: None,
            volume: 0,
            muted: false,
            battery: None,
            vpn_active: false,
            vpn_connections: Vec::new(),
            tray_items: Vec::new(),
        }
    }

    /// Renders the topbar and its active popover as a Smithay memory element.
    pub(crate) fn render(
        &mut self,
        renderer: &mut GlowRenderer,
        size: (i32, i32),
        scale: Scale<f64>,
    ) -> Vec<CustomRenderElements> {
        super::ime::poll(self);
        let screen_size = (size.0.max(1), size.1.max(1));
        if self
            .last_refresh
            .map_or(true, |last| last.elapsed() >= Duration::from_secs(2))
        {
            self.refresh();
        }
        self.logical_width = screen_size.0 as f64 / scale.x.max(f64::EPSILON);
        let time = chrono::Local::now().format("%H:%M").to_string();

        let key = format!(
            "{screen_size:?}:{:?}:{:?}",
            (scale.x.to_bits(), scale.y.to_bits()),
            (
                &self.clock,
                &time,
                &self.media,
                &self.network,
                self.wifi_enabled,
                self.volume,
                self.muted,
                self.battery,
                self.vpn_active,
                (
                    self.bluetooth_enabled,
                    self.brightness,
                    &self.vpn_connections,
                    &self.tray_items,
                &self.clipboard_entries,
                self.ime_notice.as_ref().map(|(notice, _)| notice),
                    self.calendar_month,
                    self.selected_date,
                    self.popover as u8,
                ),
            ),
        );

        if self.buffer.is_none() || self.buffer_size != Some(screen_size) {
            self.buffer = Some(MemoryRenderBuffer::new(
                Fourcc::Argb8888,
                screen_size,
                1,
                Transform::Normal,
                None,
            ));
            self.buffer_size = Some(screen_size);
            self.cache_key = None;
        }

        if self.cache_key.as_ref() != Some(&key) {
            let pixels = render_pixels(screen_size.0, screen_size.1, scale, (0, 0), |ctx| {
                self.draw(ctx, screen_size, scale)
            });
            if let (Some(pixels), Some(buffer)) = (pixels, self.buffer.as_mut()) {
                let mut context = buffer.render();
                let uploaded = context.draw(|destination| {
                    if destination.len() != pixels.len() {
                        return Err(());
                    }
                    destination.copy_from_slice(&pixels);
                    Ok(vec![Rectangle::<i32, Buffer>::from_size(
                        (screen_size.0, screen_size.1).into(),
                    )])
                });
                if uploaded.is_ok() {
                    self.cache_key = Some(key);
                }
            }
        }

        let Some(buffer) = self.buffer.as_ref() else {
            return Vec::new();
        };
        MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            Point::<f64, Physical>::from((0.0, 0.0)),
            buffer,
            None,
            None,
            None,
            Kind::Unspecified,
        )
        .map(CustomRenderElements::Memory)
        .into_iter()
        .collect()
    }

    pub(super) fn refresh(&mut self) {
        self.last_refresh = Some(Instant::now());
        self.clock = chrono::Local::now().format("%a, %b %e").to_string();

        let network = services::system::get_active_network_info();
        self.network = if network.is_connected && !network.name.is_empty() {
            network.name
        } else {
            "Offline".to_string()
        };
        self.wifi_enabled = services::system::wifi::get_wifi_enabled();
        self.bluetooth_enabled = actions::bluetooth_enabled();
        self.brightness = services::system::hardware::BacklightReader::new()
            .read()
            .map(|backlight| backlight.percent);
        let (volume, muted) = services::system::get_volume_state();
        self.volume = volume.round().clamp(0.0, 100.0) as u8;
        self.muted = muted;
        self.vpn_connections = services::system::vpn::list_vpn_connections();
        self.vpn_active = self
            .vpn_connections
            .iter()
            .any(|connection| connection.active)
            || services::system::is_vpn_active();
        self.battery = services::system::BatteryReader::new()
            .read()
            .map(|battery| battery.capacity);
        self.media = actions::read_media_title().unwrap_or_default();
        self.tray_items = services::tray::get_tray_items();
        self.clipboard_entries = crate::modules::shell::topbar::island::features::clipboard::service::get_entries();
    }

    fn draw(
        &self,
        context: &Context,
        screen: (i32, i32),
        scale: Scale<f64>,
    ) -> Result<(), cairo::Error> {
        context.set_operator(cairo::Operator::Clear);
        context.paint()?;
        context.set_operator(cairo::Operator::Over);

        let width = screen.0 as f64 / scale.x;
        drawing::draw_topbar(
            context,
            width,
            &self.clock,
            &self.media,
            self.ime_notice.as_ref().map(|(notice, _)| notice.as_str()),
            &self.network,
            self.tray_items.len(),
            self.wifi_enabled,
            self.volume,
            self.muted,
            self.battery,
            self.vpn_active,
            self.bluetooth_enabled,
            self.brightness,
        )?;

        match self.popover {
            Popover::Closed => {}
            Popover::QuickSettings => drawing::draw_quick_settings(
                context,
                width,
                self.wifi_enabled,
                self.volume,
                self.muted,
                self.network.as_str(),
                self.vpn_active,
                self.bluetooth_enabled,
                self.brightness,
                self.tray_items.len(),
            )?,
            Popover::Settings => drawing::draw_settings(
                context,
                width,
                self.wifi_enabled,
                self.vpn_active,
                self.bluetooth_enabled,
                self.brightness,
            )?,
            Popover::Tray => drawing::draw_tray(context, width, &self.tray_items)?,
            Popover::Island => drawing::draw_island(
                context,
                width,
                &self.clock,
                &self.media,
                self.clipboard_entries.len(),
            )?,
            Popover::Clipboard => {
                drawing::draw_clipboard(context, width, &self.clipboard_entries)?
            }
            Popover::Calendar => {
                calendar::draw(context, width, self.calendar_month, self.selected_date)?
            }
            Popover::Power => drawing::draw_power(context)?,
        }
        Ok(())
    }
}
