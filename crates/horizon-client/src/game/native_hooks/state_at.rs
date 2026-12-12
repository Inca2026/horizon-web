#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The state at `pos` in the world this game holds; None where the
    /// chunk isn't loaded or outside the world's height.
    pub(in crate::game) fn native_state_at(&self, pos: [i32; 3]) -> Option<BlockStateId> {
        let shape = &self.world.shape;
        let inside = (shape.min_y..shape.min_y + shape.height).contains(&pos[1]);
        (inside && self.world.loaded(pos[0], pos[2]))
            .then(|| self.world.block(pos[0], pos[1], pos[2]))
    }
}
