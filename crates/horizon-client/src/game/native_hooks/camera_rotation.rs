use super::*;

impl Game<'_> {
    /// The rotation the player's camera draws from in this frame, `partial`
    /// ticks past the last tick: Minecraft's yaw and pitch in degrees,
    /// arriving as the player's. Set them to look another way without
    /// turning the player (the server, movement and aiming keep the
    /// player's); in third person the camera orbits to match. Billboards
    /// and the fog's in-water check still follow the player. Client-side.
    pub(in crate::game) fn native_camera_rotation(
        &self,
        partial: f32,
        yaw: &mut f32,
        pitch: &mut f32,
    ) {
        let _ = (partial, yaw, pitch);
    }
}
