#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Frees a texture of `native_sky_texture`'s. Client-side.
    pub(in crate::game) fn native_drop_sky_texture(&mut self, id: u64) {
        if let Some(r) = self.renderer.as_mut() {
            r.drop_sky_texture(id);
        }
    }
}
