#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Joins server `address` (`host[:port]`, or an Eagler `ws://` /
    /// `wss://` URL in the browser) from the title screen, as Direct
    /// Connection does. False away from the title screen.
    pub(in crate::game) fn native_connect(&mut self, address: &str) -> bool {
        self.connect_from_title(address)
    }
}
