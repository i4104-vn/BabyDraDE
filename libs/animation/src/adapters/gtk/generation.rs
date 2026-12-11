use crate::domain::Cancel;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenerationToken(u64);

#[derive(Clone)]
pub struct AnimationGeneration(Rc<Cell<u64>>);

#[derive(Clone)]
pub struct GenerationGuard {
    generation: AnimationGeneration,
    token: GenerationToken,
}

impl Cancel for GenerationGuard {
    fn is_cancelled(&self) -> bool {
        !self.generation.is_current(self.token)
    }
}

impl Default for AnimationGeneration {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationGeneration {
    pub fn new() -> Self {
        Self(Rc::new(Cell::new(0)))
    }

    pub fn begin(&self) -> GenerationGuard {
        GenerationGuard {
            generation: self.clone(),
            token: self.advance(),
        }
    }

    pub fn advance(&self) -> GenerationToken {
        let next = self.0.get().wrapping_add(1);
        self.0.set(next);
        GenerationToken(next)
    }

    pub fn is_current(&self, token: GenerationToken) -> bool {
        self.0.get() == token.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guard_is_live_while_its_token_is_current() {
        let generation = AnimationGeneration::new();
        let guard = generation.begin();
        assert!(!guard.is_cancelled());
    }

    #[test]
    fn a_guard_cancels_once_the_generation_advances() {
        let generation = AnimationGeneration::new();
        let guard = generation.begin();
        let _ = generation.advance();
        assert!(guard.is_cancelled());
    }

    #[test]
    fn a_fresh_guard_after_an_advance_is_current_again() {
        let generation = AnimationGeneration::new();
        let stale = generation.begin();
        let fresh = generation.begin();
        assert!(stale.is_cancelled());
        assert!(!fresh.is_cancelled());
    }
}
