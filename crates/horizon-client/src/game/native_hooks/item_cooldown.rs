#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// How much of `stack`'s cooldown is left, 0 to 1 (`ItemCooldowns`):
    /// a shield an axe disabled, an ender pearl just thrown.
    pub(in crate::game) fn native_item_cooldown(&self, stack: &ItemStack) -> f32 {
        let info = self.items().get(&stack.item);
        let group =
            horizon_client::cooldowns::group(stack, info.and_then(|i| i.use_cooldown.as_ref()));
        self.cooldowns.percent(&group, self.clock.fraction() as f32)
    }
}
