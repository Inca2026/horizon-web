#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The game's text for `state`, `minecraft:oak_stairs[facing=north]`.
    pub(in crate::game) fn native_state_text(&self, state: BlockStateId) -> String {
        self.ghost_state_text(state)
    }
}
