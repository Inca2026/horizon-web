use super::*;

impl Game<'_> {
    /// The mouse turned the view `dx`, `dy` (0.15 degrees each, after
    /// sensitivity and invert; positive is right and down) while playing.
    /// Set `claimed` to keep it from the player, who then doesn't turn: a
    /// mod's own camera (freelook, with `native_camera_rotation`). Keys, a
    /// controller and agents still turn the player. Client-side.
    pub(in crate::game) fn native_turn(&mut self, dx: f64, dy: f64, claimed: &mut bool) {
        let _ = (dx, dy, claimed);
    }
}
