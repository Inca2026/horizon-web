#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// How many of item `item` the player carries: the inventory, the off
    /// hand and the armour slots.
    pub(in crate::game) fn native_item_count(&self, item: &str) -> u32 {
        self.inventory
            .iter()
            .chain(self.armor.iter())
            .chain(std::iter::once(&self.offhand))
            .flatten()
            .filter(|s| &*s.item == item)
            .map(|s| s.count)
            .sum()
    }
}
