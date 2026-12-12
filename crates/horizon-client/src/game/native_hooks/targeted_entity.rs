#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The id of the mob or player the crosshair is on, within reach.
    pub(in crate::game) fn native_targeted_entity(&self) -> Option<u32> {
        self.mob_hit().map(|(i, _, _)| self.mobs[i].id)
    }
}
