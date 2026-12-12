#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Opens an `http(s)://` link in the browser, without asking: the mod
    /// asked already. Anything else is refused.
    pub(in crate::game) fn native_open_url(&mut self, url: &str) -> bool {
        self.page_open_url(url)
    }
}
