#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Asks the player for a file (`accept`: the chooser's types,
    /// `.litematic,.schem`); in the browser only during a click or a key
    /// press. The file comes later from `native_take_picked_file`, with
    /// `kind` to tell requests apart. Nothing on the desktop.
    pub(in crate::game) fn native_pick_file(&mut self, kind: &str, accept: &str) {
        self.ghost_pick_file(kind, accept);
    }
}
