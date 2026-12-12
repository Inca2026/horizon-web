use super::*;

impl Game<'_> {
    /// The enchantment glint's colour in this frame, `[r, g, b]` from 0 to
    /// 1, on items in the world, in hand, in the GUI and on armour; white is
    /// vanilla's. Its speed and strength stay the game's options.
    /// Client-side.
    pub(in crate::game) fn native_glint_color(&self, tint: &mut [f32; 3]) {
        let _ = tint;
    }
}
