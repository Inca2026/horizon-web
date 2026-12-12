use super::*;

impl Game<'_> {
    /// Which first-person pose `hand`'s item `stack` takes, before it's
    /// placed (`ItemInHandRenderer.renderArmWithItem`'s choice): `using` it,
    /// `swing` the attack swing's progress. Set `pose` to draw it another
    /// way (an old block-hit, a swing while using); drawing only.
    /// Client-side.
    pub(in crate::game) fn native_item_pose(
        &self,
        hand: horizon_client::first_person::Hand,
        stack: &ItemStack,
        using: bool,
        swing: f32,
        pose: &mut horizon_client::first_person::ItemPose,
    ) {
        let _ = (hand, stack, using, swing, pose);
    }
}
