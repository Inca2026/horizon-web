#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The stack the player wears or holds in `slot`: `head`, `chest`,
    /// `legs`, `feet`, `mainhand` or `offhand`.
    pub(in crate::game) fn native_equipped(&self, slot: &str) -> Option<&ItemStack> {
        match slot {
            "head" => self.armor[0].as_ref(),
            "chest" => self.armor[1].as_ref(),
            "legs" => self.armor[2].as_ref(),
            "feet" => self.armor[3].as_ref(),
            "mainhand" => self.stack_in(self.selected),
            "offhand" => self.offhand.as_ref(),
            _ => None,
        }
    }
}
