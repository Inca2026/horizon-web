#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Opens a folder of the game's in the system's file manager (the
    /// desktop only).
    pub(in crate::game) fn native_open_path(&mut self, path: &str) {
        self.page_open_path(path);
    }
}
