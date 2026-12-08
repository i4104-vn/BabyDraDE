pub mod engine;
pub mod features;
pub mod registry;
pub mod services;
pub mod ui;
pub use engine::{
    IslandCtx, IslandFeature, IslandViewHandle, CAPSULE_HEIGHT, CAPSULE_WIDTH, PLAYER_CAPSULE_WIDTH,
};
pub use ui::capsule::IslandCapsule;
pub use ui::{IslandPopover, NotchWidget};
