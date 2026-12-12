use super::*;

impl Game<'_> {
    /// The colour hurt mobs and players flash in this frame, `[r, g, b,
    /// strength]` from 0 to 1: it arrives as vanilla's red at 0.3. One
    /// colour for every entity. Client-side.
    pub(in crate::game) fn native_hit_color(&self, color: &mut [f32; 4]) {
        let _ = color;
    }
}
