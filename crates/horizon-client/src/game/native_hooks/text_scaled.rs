#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// A line of text as `native_text` draws it, in `argb` (translucent
    /// too), scaled `scale` times about its top left.
    pub(in crate::game) fn native_text_scaled(
        &self,
        batch: &mut HudBatch,
        text: &str,
        at: [f32; 2],
        argb: u32,
        shadow: bool,
        scale: f32,
    ) {
        let [a, r, g, b] = argb.to_be_bytes();
        if a == 0 {
            return;
        }
        let start = batch.vertices.len();
        batch.text_styled(
            &self.gui.atlas,
            &Text::literal(text),
            at[0],
            at[1],
            rgba(r, g, b, a),
            shadow,
        );
        if scale != 1.0 {
            batch.scale_since(start, at[0], at[1], scale, scale);
        }
    }
}
