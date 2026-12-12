#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Whether the world played is a server's (the pause menu's Disconnect),
    /// not one of this game's own.
    pub(in crate::game) fn native_external_server(&self) -> bool {
        self.ui_external_server()
    }
}
