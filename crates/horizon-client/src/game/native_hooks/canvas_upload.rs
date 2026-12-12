#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Copies `rgba` (`size[0]` by `size[1]` pixels, unpremultiplied) into
    /// the mod canvas (`MOD_CANVAS_SPRITE`, 2048 by 1024) at `at`, before
    /// the next frame draws; draw it with `native_sprite` and a part of the
    /// canvas. A new atlas (a resource reload, `client_resources_reloaded`)
    /// starts blank. False when it doesn't fit or the atlas has no canvas
    /// yet (the boot screen's).
    pub(in crate::game) fn native_canvas_upload(
        &mut self,
        at: [u32; 2],
        size: [u32; 2],
        rgba: Vec<u8>,
    ) -> bool {
        let (cw, ch) = horizon_client::hud::MOD_CANVAS_SIZE;
        let Some(rect) = self
            .gui
            .atlas
            .sprites
            .get(horizon_client::hud::MOD_CANVAS_SPRITE)
            .copied()
        else {
            return false;
        };
        if at[0] + size[0] > cw
            || at[1] + size[1] > ch
            || rgba.len() != (size[0] * size[1] * 4) as usize
        {
            return false;
        }
        let (w, h) = (self.gui.atlas.width as f32, self.gui.atlas.height as f32);
        self.map_patches.push(horizon_client::font::Patch {
            x: (rect.u0 * w).round() as u32 + at[0],
            y: (rect.v0 * h).round() as u32 + at[1],
            width: size[0],
            height: size[1],
            rgba,
        });
        true
    }
}
