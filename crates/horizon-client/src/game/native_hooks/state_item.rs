#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The id of the item that places `state` (`minecraft:torch` for a wall
    /// torch); None when no item does.
    pub(in crate::game) fn native_state_item(&self, state: BlockStateId) -> Option<String> {
        let item = &self.res.facts().get(state).item;
        (!item.is_empty() && &**item != "minecraft:air").then(|| item.to_string())
    }
}
