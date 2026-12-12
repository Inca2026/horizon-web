#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The players the server lists in its tab list, by UUID, with their
    /// names; empty outside a server.
    pub(in crate::game) fn native_tab_players(&self) -> std::collections::HashMap<u128, String> {
        self.remote
            .as_ref()
            .map(|r| r.tab_names())
            .unwrap_or_default()
    }
}
