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

use super::{animation::TopbarAnimation, calendar, drawing};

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
    pub(super) visual_popover: Popover,
    pub(super) last_refresh: Option<Instant>,
    pub(super) clock: String,
    pub(super) calendar_month: NaiveDate,
    pub(super) selected_date: NaiveDate,
    pub(super) clipboard_entries: Vec<services::system::clipboard::ClipboardEntry>,
    pub(super) ime_state: Option<super::ime::ImeSnapshot>,
    pub(super) ime_notice: Option<(String, Instant)>,
    pub(super) animation: TopbarAnimation,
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
            visual_popover: Popover::Closed,
            last_refresh: None,
            clock: String::new(),
            calendar_month,
            selected_date: today,
            clipboard_entries: Vec::new(),
            ime_state: None,
            ime_notice: None,
            animation: TopbarAnimation::default(),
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
        let now = Instant::now();
        let frame = self.animation.sample(now);
        if matches!(self.popover, Popover::Closed) && !self.animation.is_animating_at(now) {
            self.visual_popover = Popover::Closed;
        }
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
                    self.visual_popover as u8,
                    frame.popover_opacity.to_bits(),
                    frame.popover_offset_y.to_bits(),
                    frame.popover_scale.to_bits(),
                    frame.notice_opacity.to_bits(),
                    frame.island_scale.to_bits(),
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
                self.draw(ctx, screen_size, scale, frame)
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

    pub(crate) fn sync_ime(&mut self, registry: &ime::EngineRegistry) {
        super::ime::sync(self, registry);
    }

    fn draw(
        &self,
        context: &Context,
        screen: (i32, i32),
        scale: Scale<f64>,
        frame: super::animation::AnimationFrame,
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
            (frame.notice_opacity > 0.001)
                .then(|| {
                    self.ime_notice
                        .as_ref()
                        .map(|(notice, _)| (notice.as_str(), frame.notice_opacity))
                })
                .flatten(),
            &self.network,
            self.tray_items.len(),
            self.wifi_enabled,
            self.volume,
            self.muted,
            self.battery,
            self.vpn_active,
            self.bluetooth_enabled,
            self.brightness,
            frame.island_scale,
        )?;

        if !matches!(self.visual_popover, Popover::Closed) && frame.popover_opacity > 0.001 {
            let anchor_x = match self.visual_popover {
                Popover::Island => width / 2.0,
                Popover::Power => 8.0,
                _ => width - POPOVER_WIDTH / 2.0 - 12.0,
            };
            context.save()?;
            context.translate(anchor_x, POPOVER_TOP);
            context.translate(0.0, frame.popover_offset_y);
            context.scale(frame.popover_scale, frame.popover_scale);
            context.translate(-anchor_x, -POPOVER_TOP);
            context.push_group();
            match self.visual_popover {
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
                Popover::Closed => {}
            }
            let group = context.pop_group()?;
            context.set_source(&group)?;
            context.paint_with_alpha(frame.popover_opacity)?;
            context.restore()?;
        }
        Ok(())
    }

    pub(super) fn set_popover(&mut self, popover: Popover) {
        if self.popover == popover {
            return;
        }
        self.popover = popover;
        let now = Instant::now();
        if matches!(popover, Popover::Closed) {
            self.animation.set_popover_open(false, now);
        } else {
            self.visual_popover = popover;
            self.animation.set_popover_open(true, now);
            if matches!(popover, Popover::Island) {
                self.animation.pulse_island(now);
            }
        }
        self.cache_key = None;
    }

    pub(super) fn notify_ime_change(&mut self) {
        self.animation.show_notice(Instant::now());
        self.cache_key = None;
    }

    pub(super) fn clear_ime_notice(&mut self) {
        self.animation.hide_notice(Instant::now());
        self.cache_key = None;
    }
}
