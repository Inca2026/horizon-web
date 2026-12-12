#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Copies `text` to the clipboard.
    pub(in crate::game) fn native_set_clipboard(&mut self, text: &str) {
        use horizon_client::clipboard::Clipboard;
        self.clipboard.set(text);
    }
}
