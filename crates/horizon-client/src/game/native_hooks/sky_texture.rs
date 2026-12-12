#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Uploads a custom sky's texture for `native_sky_layers` (`width` by
    /// `height` RGBA, rows packed: a cube's six faces in OptiFine's 3 by 2
    /// grid): its id, or none (no renderer, a wrong size, larger than the
    /// GPU takes, or 64 kept already). It stays until
    /// `native_drop_sky_texture`, or until the renderer is replaced (a
    /// resource reload, a new device): check with `native_has_sky_texture`.
    /// Client-side.
    pub(in crate::game) fn native_sky_texture(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Option<u64> {
        self.renderer.as_mut()?.sky_texture(width, height, rgba)
    }
}
