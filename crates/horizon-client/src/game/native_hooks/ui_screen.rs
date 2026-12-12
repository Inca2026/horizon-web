#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The screen showing, as one id: `title` (the title screen's main
    /// page), `title_worlds`, `title_create`, `title_multiplayer`,
    /// `title_other` (its other pages), `options`, `loading` (a world or a
    /// server on its way), and in a world `Screen::id`'s (`playing`,
    /// `paused`, `inventory`, `chat`, `mod`...).
    pub(in crate::game) fn native_ui_screen(&self) -> &'static str {
        self.ui_screen_id()
    }
}
