#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The most wear item `item` takes (`DataComponents.MAX_DAMAGE`), 0 for
    /// one that doesn't wear or an unknown item.
    pub(in crate::game) fn native_max_damage(&self, item: &str) -> u32 {
        self.items().get(item).map_or(0, |i| i.max_damage)
    }
}
