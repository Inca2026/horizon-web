#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Whether texture `id` of `native_sky_texture`'s is still there.
    /// Client-side.
    pub(in crate::game) fn native_has_sky_texture(&self, id: u64) -> bool {
        self.renderer
            .as_ref()
            .is_some_and(|r| r.has_sky_texture(id))
    }
}
