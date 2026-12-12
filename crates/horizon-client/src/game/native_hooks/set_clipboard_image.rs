#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Puts a PNG on the clipboard as an image; false where it can't be.
    pub(in crate::game) fn native_set_clipboard_image(&mut self, png: &[u8]) -> bool {
        self.page_clipboard_image(png)
    }
}
