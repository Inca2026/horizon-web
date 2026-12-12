#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The default state of `state`'s block: two states are of the same
    /// block when these are equal.
    pub(in crate::game) fn native_state_default(&self, state: BlockStateId) -> BlockStateId {
        let name = &self.res.facts().get(state).name;
        self.pack
            .assets
            .registry
            .default_state(name)
            .unwrap_or(state)
    }
}
