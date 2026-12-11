mod ports;
mod router;

#[cfg(test)]
mod testing;

pub use ports::{
    AnimationHandle, AnimationTarget, PendingCallback, PlayOptions, RenderEngine, RenderId,
    RenderTick, SourceBinding, TargetBinding,
};
pub use router::AnimationRouter;
