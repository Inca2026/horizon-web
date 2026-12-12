#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Lights the world fully, as Horizon's Fullbright extra does, while
    /// `on`; off leaves it to that extra. Not kept: a mod sets it each frame.
    pub(in crate::game) fn native_set_fullbright(&mut self, on: bool) {
        let on = on || self.settings.extras.fullbright;
        if let Some(r) = self.renderer.as_mut() {
            r.fullbright = on;
        }
    }
}
