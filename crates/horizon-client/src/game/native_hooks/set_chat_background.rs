#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The chat's backdrop opacity (0 to 1) while `opacity` is some; none
    /// gives it back to Text Background Opacity. Not kept: options.txt is
    /// untouched, and a mod sets it each frame.
    pub(in crate::game) fn native_set_chat_background(&mut self, opacity: Option<f64>) {
        let own = f64::from(self.settings.text_background_opacity);
        self.ui.chat.options.background_opacity = opacity.map_or(own, |o| o.clamp(0.0, 1.0));
    }
}
