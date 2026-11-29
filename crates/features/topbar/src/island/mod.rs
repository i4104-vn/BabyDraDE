
pub mod engine;
pub mod features;
pub mod registry;
pub mod services;
pub mod ui;

pub use services::{ipc, poller};
pub use ui::capsule::IslandCapsule as DynamicIsland;
pub use ui::{IslandPopover, NotchWidget};

pub use engine::{
    IslandCtx, IslandFeature, IslandViewHandle, CAPSULE_HEIGHT, CAPSULE_WIDTH, PLAYER_CAPSULE_WIDTH,
};
