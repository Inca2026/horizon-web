#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The player's food level (0 to 20) and saturation, in a world.
    pub(in crate::game) fn native_food(&self) -> Option<(i32, f32)> {
        let food = &self.player.as_ref()?.health.food;
        Some((food.food, food.saturation))
    }
}
