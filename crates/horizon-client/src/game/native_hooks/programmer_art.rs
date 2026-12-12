#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Whether the built-in Programmer Art pack (pre-1.14 textures) is on.
    pub(in crate::game) fn native_programmer_art(&self) -> bool {
        self.settings
            .resource_packs
            .iter()
            .any(|id| id == "programmer_art")
    }
}
