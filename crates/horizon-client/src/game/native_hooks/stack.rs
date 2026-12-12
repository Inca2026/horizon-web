#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// `stack`'s icon with its components (glint, potion colour, a head's
    /// skin), top left at `at`, 16 GUI pixels; with `decorations`, its count
    /// and wear bar too, as in a slot.
    pub(in crate::game) fn native_stack(
        &self,
        batch: &mut HudBatch,
        stack: &ItemStack,
        at: [f32; 2],
        decorations: bool,
    ) {
        self.draw_item_model(batch, stack, at[0], at[1]);
        if decorations {
            self.draw_item_decorations(batch, stack, at[0], at[1], None);
        }
    }
}
