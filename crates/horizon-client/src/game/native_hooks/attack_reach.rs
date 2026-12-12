use super::*;

impl Game<'_> {
    /// The player hit a mob `distance` blocks from their eye, along the
    /// crosshair (`Minecraft.startAttack`'s hit result): the reach of a hit.
    /// Client-side, before the attack is made.
    pub(in crate::game) fn native_attack_reach(&mut self, distance: f64) {
        let _ = distance;
    }
}
