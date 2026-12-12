use super::*;

impl Game<'_> {
    /// The first-person pose of `hand`'s item `stack` (`using` it, as a
    /// shield held up), after `ItemInHandRenderer` placed it: multiply
    /// `pose` on the right to move or scale the item in its own space
    /// (`pose * Mat4::from_scale(..)` draws it smaller). It moves only the
    /// drawn item: reach, hits and blocking are unchanged. Client-side.
    pub(in crate::game) fn native_hand_pose(
        &self,
        hand: horizon_client::first_person::Hand,
        stack: &ItemStack,
        using: bool,
        pose: &mut glam::Mat4,
    ) {
        let _ = (hand, stack, using, pose);
    }
}
