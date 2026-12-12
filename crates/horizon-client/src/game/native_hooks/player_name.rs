#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The player's name, as the game shows it.
    pub(in crate::game) fn native_player_name(&self) -> String {
        self.options.player_name()
    }
}
