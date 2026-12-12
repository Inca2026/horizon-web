#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The clipboard's text (empty with none).
    pub(in crate::game) fn native_clipboard(&mut self) -> String {
        use horizon_client::clipboard::Clipboard;
        self.clipboard.get()
    }
}
