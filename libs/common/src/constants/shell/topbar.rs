use std::time::Duration;

pub const TOPBAR_NAMESPACE: &str = "babydra-topbar";
pub const DISMISS_NAMESPACE: &str = "babydra-dismiss";
pub const TOPBAR_HEIGHT: i32 = 36;
pub const TOPBAR_EXCLUSIVE_ZONE: i32 = 38;
pub const PANEL_MARGIN_X: i32 = 8;
pub const PANEL_MARGIN_Y: i32 = 8;
pub const PANEL_SKELETON_HEIGHT: i32 = 28;

pub const ICON_REVEAL_BASE_DELAY_MS: u64 = 90;
pub const ICON_REVEAL_STAGGER_MS: u64 = 85;
pub const ICON_REVEAL_ANIMATION_MS: u64 = 420;
pub const ICON_REVEAL_CLASS: &str = "topbar-icon-reveal";

pub const TRAY_ICON_SIZE: i32 = 16;
pub const TRAY_COMPACT_ICON_COUNT: usize = 2;
pub const TRAY_COMPACT_CELL_COUNT: usize = TRAY_COMPACT_ICON_COUNT + 1;
pub const TRAY_CELL_SPACING: i32 = 4;
pub const TRAY_BOX_H_PADDING: i32 = 12;
pub const TRAY_FALLBACK_CELL_WIDTH: i32 = 24;
pub const TRAY_EXPAND_DURATION_MS: u64 = 180;
pub const TRAY_COLLAPSE_DURATION_MS: u64 = 150;
pub const TRAY_EXPAND_STAGGER_MS: u64 = 65;

pub const APP_MENU_MAX_DISCOVERY_RETRIES: u8 = 2;
pub const LAYOUT_HOVER_GRACE: Duration = Duration::from_millis(150);
pub const LAYOUT_POLL_INTERVAL: Duration = Duration::from_millis(1000);
pub const ISLAND_RESTORE_DELAY: Duration = Duration::from_millis(200);
pub const ISLAND_GAP: f64 = 4.0;

pub const MOTION_EXPAND_MS: u64 = 220;
pub const POPOVER_SLIDE_DISTANCE: i32 = 15;

pub const ISLAND_BUS_NAME: &str = "org.babydra.Island";
pub const ISLAND_OBJECT_PATH: &str = "/org/babydra/Island";
pub const ISLAND_INTERFACE: &str = "org.babydra.Island";
pub const ISLAND_MAX_INIT_ATTEMPTS: u32 = 3;
pub const ISLAND_RETRY_DELAY: Duration = Duration::from_secs(2);
pub const TOPBAR_PRELOAD_TASK_TIMEOUT: Duration = Duration::from_secs(3);

pub const VOLUME_MAX_DEVICE_CHARS: usize = 32;

pub const APP_WINDOWS_POPOVER_TITLE_MAX_CHARS: usize = 20;
pub const APP_WINDOWS_POPOVER_TOGGLE_GUARD_MS: u64 = 350;
pub const APP_WINDOWS_POPOVER_GROUP_THRESHOLD: usize = 10;
pub const BYTES_PER_MIB: u64 = 1024 * 1024;
