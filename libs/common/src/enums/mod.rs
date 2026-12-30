mod animation;
pub mod compositor;
mod interaction;
pub mod ipc;
pub mod screenshot;
mod system;
pub mod tools;

pub use animation::{Easing, GpuProperty, SlideDirection, VisibilityAfter};
pub use compositor::{ChordKey, SearchAction, SearchCategory};
pub mod greeter;
pub use greeter::GreeterAuthStep;
pub use interaction::{action, dock, gesture, keyboard};
pub use interaction::{Action, DockSide, KeyboardAction, SwipeDirection, WindowIntent};
pub use interaction::{
    BluetoothPowerState, BlurAllMode, CaretSelection, CaretUnit, CursorVisibility, FileEntryKind,
    SwitchCheckedState, SwitcherDirection, TouchEdge, VpnConnectionState, WifiPowerState,
    WindowPlacementMode,
};
#[cfg(feature = "serde")]
pub use ipc::ReadResult;
pub use ipc::{IpcPeerState, PeerReadError};
pub use screenshot::{Drawing, ScreenshotTool, SelectionFinish};
pub use system::{island, lock, power};
pub use system::{
    ApplicationError, BatteryNotice, BatteryRefreshMode, CavaInputMethod, CavaMode, HoverState,
    IslandBracketVisibility, IslandIpcCommand, LockAuthenticationOutcome, LockEntryReveal,
    LockError, LockKeyboardRole, LockState, LockView, MuteState, NetworkConnectionState,
    NetworkKind, NightLightState, PlaybackState, PointerLockState, PowerAction, PowerSource,
    RecordingAlertState, RecordingArea, RecordingError, RecordingMode, RecordingStatus,
    RegistrationError, TrayExpansionState, TrayIconSync, TraySyncMode, WallpaperFreeze,
    WallpaperReadiness, WifiSignalLevel,
};
pub use tools::{AppPackageAction, ChooserAction, PowerProfile, SettingsIconKind};
