
pub(crate) mod bridge;
pub(crate) mod facade;

pub(crate) use facade::{runtime, state};

pub(crate) use runtime::{BabydraState, CalloopData, ClientState, RuntimeResources};
pub(crate) use state::{
    ClipboardState, ConfigSnapshot, InputState, OverlayState, RenderState, WaylandRuntime,
    WindowRegistry,
};
