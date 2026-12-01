mod en;
mod engine;
mod error;
mod model;
mod registry;
mod vi;

pub use en::EnglishEngine;
pub use engine::InputEngine;
pub use error::ImeError;
pub use model::{Charset, EngineId, EngineUpdate, KeyEvent, KeyState, MethodId, Modifiers};
pub use registry::EngineRegistry;
pub use vi::VietnameseEngine;

pub fn builtin_registry() -> EngineRegistry {
    let mut registry = EngineRegistry::new();
    registry
        .register(Box::new(EnglishEngine::new()))
        .expect("built-in engine identifiers are unique");
    registry
        .register(Box::new(VietnameseEngine::new()))
        .expect("built-in engine identifiers are unique");
    registry
}
