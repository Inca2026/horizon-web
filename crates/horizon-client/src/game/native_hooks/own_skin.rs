#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The player's skin as their profile has it: 64 by 64 RGBA pixels, and
    /// whether its arms are slim. Read from the files each call.
    pub(in crate::game) fn native_own_skin(&self) -> Option<(Vec<u8>, bool)> {
        self.ui_own_skin()
    }
}
