use super::*;

impl Game<'_> {
    /// Each tick the game takes input, whether the sprint and sneak keys
    /// count as held (`KeyboardInput.tick`, and the input the server
    /// hears): they arrive as the mappings' own state, Toggle options
    /// included. Set them for a mod's own latch or "always sprint". Whether
    /// the player can sprint stays the game's call. Client-side.
    pub(in crate::game) fn native_movement_keys(&self, sprint: &mut bool, sneak: &mut bool) {
        let _ = (sprint, sneak);
    }
}
