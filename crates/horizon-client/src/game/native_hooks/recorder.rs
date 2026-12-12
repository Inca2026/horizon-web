#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The page's screen recorder (the browser build only): whether there is one,
    /// its state (0 none, 1 starting, 2 recording), why it last failed, and how
    /// long it's recorded.
    pub(in crate::game) fn native_recorder(&self) -> (bool, u32, String, u64) {
        self.page_recorder()
    }
}
