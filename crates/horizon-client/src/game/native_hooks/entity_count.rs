#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// How many entries `native_entity` walks.
    pub(in crate::game) fn native_entity_count(&self) -> usize {
        self.mobs.len()
    }
}
