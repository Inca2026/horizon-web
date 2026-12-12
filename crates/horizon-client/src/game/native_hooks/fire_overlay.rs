use super::*;

impl Game<'_> {
    /// How far below its place the first-person fire overlay is drawn
    /// (`ScreenEffectRenderer.renderFire`), in flame heights: 0 is vanilla's,
    /// 0.25 shows only its top three quarters. Asked while the player burns.
    /// Client-side.
    pub(in crate::game) fn native_fire_overlay(&self, lower: &mut f32) {
        let _ = lower;
    }
}
