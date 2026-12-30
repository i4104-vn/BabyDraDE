use super::cava::CavaSource;
use super::ui;
use crate::adapters::inbound::topbar::island::{IslandCtx, IslandFeature, PLAYER_CAPSULE_WIDTH};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::domain::island::{
    merge_transient_metadata, parse_metadata, PlayerMetadata as PlayerMeta,
};
use common::constants::island::CAPSULE_HEIGHT;
use common::constants::visual::animation::VISUALIZER_BAR_COUNT;
use common::enums::PlaybackState;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use ui::MediaPopover;

use common::constants::island::MEDIA_PRIORITY;

pub struct MediaFeature {
    pub(super) container: gtk4::Box,
    pub(super) track_label: gtk4::Label,
    pub(super) art: gtk4::Picture,
    pub(super) popover: RefCell<Option<MediaPopover>>,
    pub(super) latest: Rc<RefCell<Option<String>>>,
    pub(super) last_raw: Option<String>,
    pub(super) cached: PlayerMeta,
    pub(super) player_active: bool,
    pub(super) song_key: String,
    pub(super) art_loaded: Cell<bool>,
    pub(super) playing_state: Rc<Cell<bool>>,
    pub(super) cava_source: Rc<RefCell<CavaSource>>,
    pub(super) play_state: Cell<Option<bool>>,
    pub(super) pos_base: Cell<f64>,
    pub(super) pos_at: Cell<Instant>,
    pub(super) len_secs: Cell<f64>,
    pub(super) art_tx: tokio::sync::mpsc::UnboundedSender<(String, Vec<u8>)>,
    pub(super) art_rx: Option<tokio::sync::mpsc::UnboundedReceiver<(String, Vec<u8>)>>,
    pub(super) current_art_url: Rc<RefCell<String>>,
    pub(super) reader: Arc<dyn TopbarReadPort>,
    pub(super) commands: Arc<dyn TopbarCommandPort>,
}

impl MediaFeature {
    pub fn new(reader: Arc<dyn TopbarReadPort>, commands: Arc<dyn TopbarCommandPort>) -> Self {
        Self::build_widgets(reader, commands)
    }

    fn refresh(&mut self, ctx: &IslandCtx) {
        let raw_changed = self.latest.borrow().as_deref() != self.last_raw.as_deref();
        if raw_changed {
            self.last_raw.clone_from(&self.latest.borrow());
            let (metadata, active) = self
                .last_raw
                .as_deref()
                .map(parse_metadata)
                .unwrap_or_default();
            self.cached = merge_transient_metadata(&self.cached, metadata);
            self.player_active = active;
            self.pos_base.set(self.cached.position_secs);
            self.pos_at.set(Instant::now());
            self.len_secs.set(self.cached.length_secs);
        }

        if !self.player_active {
            if let Some(popover) = self.popover.borrow().as_ref() {
                if popover.is_visible() {
                    popover.popdown();
                }
            }
        }

        let playing = self.player_active && self.cached.playing;
        self.playing_state.set(playing);
        let playback = if playing {
            PlaybackState::Playing
        } else {
            PlaybackState::Paused
        };
        self.cava_source
            .borrow_mut()
            .poll(playback, VISUALIZER_BAR_COUNT);

        if self.player_active {
            ctx.show();
        } else {
            ctx.hide();
        }

        if raw_changed {
            self.update_view();
        }
        if playing && self.cached.art_url.is_empty() {
            self.art_loaded.set(false);
        }
    }
}

impl IslandFeature for MediaFeature {
    fn id(&self) -> &'static str {
        "media_player"
    }

    fn priority(&self) -> u32 {
        MEDIA_PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (PLAYER_CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn capsule_class(&self) -> Option<&'static str> {
        Some("active-music")
    }

    fn is_alive(&self) -> bool {
        self.player_active
    }

    fn is_popover_open(&self) -> bool {
        self.popover
            .borrow()
            .as_ref()
            .is_some_and(|popover| popover.is_visible())
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        let popover = MediaPopover::new(
            &ctx.capsule(),
            self.commands.clone(),
            self.cava_source.clone(),
            self.playing_state.clone(),
        );
        self.start_art_receiver(popover.art_container.clone());
        *self.popover.borrow_mut() = Some(popover);
        self.container.clone().upcast()
    }

    fn tick(&mut self, ctx: &IslandCtx) {
        self.refresh(ctx);
        self.update_progress();
    }

    fn on_click(&mut self) {
        if let Some(popover) = self.popover.borrow().as_ref() {
            popover.toggle();
        }
    }

    fn on_hide(&mut self) {
        if let Some(popover) = self.popover.borrow().as_ref() {
            popover.popdown();
        }
    }
}
