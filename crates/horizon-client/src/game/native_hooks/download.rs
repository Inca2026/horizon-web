#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Hands `data` to the player as a file called `name`: a download in
    /// the browser. False where there's no such thing (the desktop, which
    /// shows the folder instead).
    pub(in crate::game) fn native_download(&mut self, name: &str, data: Vec<u8>) -> bool {
        self.page_download(name, data)
    }
}
