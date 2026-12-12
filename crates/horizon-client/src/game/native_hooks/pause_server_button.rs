#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The pause menu's server button, as vanilla shows it: the
    /// `pause_screen_additions` dialog's label and `additions`, or "Server
    /// Links..." and `links` when the server sent links; `native_open` does
    /// the action. None when the server has neither.
    pub(in crate::game) fn native_pause_server_button(&self) -> Option<(String, &'static str)> {
        if let Some((label, _)) = self.pause_screen_additions() {
            return Some((label.plain(), "additions"));
        }
        (!self.server_links().is_empty())
            .then(|| (Text::translate("menu.server_links", &[]).plain(), "links"))
    }
}
