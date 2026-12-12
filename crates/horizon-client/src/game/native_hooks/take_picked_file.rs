#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The file the player picked since the last call, if it was asked for
    /// with `kind`: its name and bytes. Another kind's is left for its asker.
    pub(in crate::game) fn native_take_picked_file(
        &mut self,
        kind: &str,
    ) -> Option<(String, Vec<u8>)> {
        self.ghost_take_picked_file(kind)
    }
}
