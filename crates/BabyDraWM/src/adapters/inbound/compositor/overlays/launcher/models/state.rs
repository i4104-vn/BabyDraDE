use crate::adapters::inbound::compositor::overlays::launcher::search::{
    SearchBackdropKey, SearchPanelKey, SearchRegion, SearchState,
};
use gtk4::{
    gdk_pixbuf::Pixbuf,
    gio::{prelude::*, AppInfo},
};
use smithay::backend::renderer::element::memory::MemoryRenderBuffer;
use ui_kit::components::dock::{DockLayout, DockSide, DockState};

pub(crate) type BufferRegion = (i32, i32, i32, i32);
pub(crate) type CacheKey = (usize, Option<usize>, u64, u64, BufferRegion, u64);
pub(crate) type BackdropKey = ((i32, i32), u64, u64, u64);

pub(crate) struct LauncherApp {
    pub(crate) name: String,
    pub(crate) name_lower: String,
    pub(crate) info: AppInfo,
    pub(crate) icon: Option<Pixbuf>,
}

pub(crate) struct LauncherState {
    pub(crate) apps: Vec<LauncherApp>,
    pub(crate) visible: bool,
    pub(crate) dock: DockState,
    pub(crate) center_y: f64,
    pub(crate) buffer: Option<MemoryRenderBuffer>,
    pub(crate) region: Option<BufferRegion>,
    pub(crate) cache_key: Option<CacheKey>,
    pub(crate) backdrop_buffer: Option<MemoryRenderBuffer>,
    pub(crate) backdrop_size: Option<(i32, i32)>,
    pub(crate) backdrop_cache_key: Option<BackdropKey>,
    pub(crate) search: SearchState,
    pub(crate) search_panel_buffer: Option<MemoryRenderBuffer>,
    pub(crate) search_panel_region: Option<SearchRegion>,
    pub(crate) search_panel_key: Option<SearchPanelKey>,
    pub(crate) search_backdrop_buffer: Option<MemoryRenderBuffer>,
    pub(crate) search_backdrop_size: Option<(i32, i32)>,
    pub(crate) search_backdrop_key: Option<SearchBackdropKey>,
}

impl Default for LauncherState {
    fn default() -> Self {
        Self::new()
    }
}

impl LauncherState {
    pub(crate) fn new() -> Self {
        let mut apps: Vec<LauncherApp> = AppInfo::all()
            .into_iter()
            .filter(|info| info.should_show())
            .map(|info| {
                let id = info.id().map(|id| id.to_string()).unwrap_or_default();
                let name = info.display_name().to_string();
                let name_lower = name.to_lowercase();
                LauncherApp {
                    name,
                    name_lower,
                    icon: ui_kit::get_app_icon_pixbuf_any(&id, 96),
                    info,
                }
            })
            .collect();
        apps.sort_by(|left, right| left.name_lower.cmp(&right.name_lower));

        Self {
            apps,
            visible: false,
            dock: DockState::new(),
            center_y: 0.0,
            buffer: None,
            region: None,
            cache_key: None,
            backdrop_buffer: None,
            backdrop_size: None,
            backdrop_cache_key: None,
            search: SearchState::new(),
            search_panel_buffer: None,
            search_panel_region: None,
            search_panel_key: None,
            search_backdrop_buffer: None,
            search_backdrop_size: None,
            search_backdrop_key: None,
        }
    }

    pub(crate) fn panel(&self) -> DockLayout {
        DockLayout::new(self.apps.len(), self.center_y, 0.0, DockSide::Left)
    }

    pub(crate) fn slide_offset(&self) -> f64 {
        self.dock.slide_offset(DockSide::Left)
    }
}
