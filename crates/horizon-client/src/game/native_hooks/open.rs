#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Opens one of the game's screens or does one of its menu actions, as
    /// its button would: `singleplayer`, `multiplayer`, `options`,
    /// `language`, `accessibility`, `packs`, `credits`, `quit`, `resume`,
    /// `pause`, `disconnect`, `advancements`, `stats`, `lan`, `title`. False
    /// when it isn't one, or can't be done here (`resume` on the title).
    /// In a world, also the pause menu's `links`, `additions` (its
    /// `pause_screen_additions` dialog), `report_bugs`, `feedback` and
    /// `social`.
    pub(in crate::game) fn native_open(&mut self, what: &str) -> bool {
        self.open_ui(what)
    }
}
