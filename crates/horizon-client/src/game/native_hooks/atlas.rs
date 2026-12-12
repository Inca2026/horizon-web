#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The GUI atlas the HUD draws from: its sprites, the mod canvas and the
    /// font, for a mod that draws into a batch itself.
    pub(in crate::game) fn native_atlas(&self) -> &horizon_client::hud::HudAtlas {
        &self.gui.atlas
    }
}
