#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Whether `state` is air of any kind (cave air too).
    pub(in crate::game) fn native_state_is_air(&self, state: BlockStateId) -> bool {
        self.ghost_state_is_air(state)
    }
}
