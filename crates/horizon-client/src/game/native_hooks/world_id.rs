#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The world played, named stably for a mod's files: `world/<save
    /// folder>` in single player, `server/<address in lower case>` on a
    /// server or LAN; None outside a world.
    pub(in crate::game) fn native_world_id(&self) -> Option<String> {
        self.ui_world_id()
    }
}
