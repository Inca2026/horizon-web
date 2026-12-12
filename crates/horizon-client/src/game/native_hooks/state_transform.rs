#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// `state` mirrored (`mirror`: 0 none, 1 east-west as `Mirror.FRONT_BACK`,
    /// 2 north-south as `LEFT_RIGHT`), then turned `turns` quarter turns
    /// clockwise seen from above, as structures turn their blocks
    /// (`BlockState.mirror`, `rotate`).
    pub(in crate::game) fn native_state_transform(
        &self,
        state: BlockStateId,
        mirror: u8,
        turns: u8,
    ) -> BlockStateId {
        use horizon_world::worldgen::structure::{Mirror, Rotation};
        let Some(t) = self.state_transforms() else {
            return state;
        };
        let mirrored = match mirror {
            1 => t.mirror(state, Mirror::FrontBack),
            2 => t.mirror(state, Mirror::LeftRight),
            _ => state,
        };
        let rotation = match turns % 4 {
            1 => Rotation::Clockwise90,
            2 => Rotation::Clockwise180,
            3 => Rotation::Counterclockwise90,
            _ => Rotation::None,
        };
        t.rotate(mirrored, rotation)
    }
}
