#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Where `at` (world coordinates) shows on the HUD, in GUI pixels from
    /// the top left; none behind the camera. From the last frame's camera,
    /// as the locator bar is: a frame late, without view bobbing.
    pub(in crate::game) fn native_project(&self, at: [f64; 3]) -> Option<[f32; 2]> {
        let (camera, yaw, pitch, fov) = self.locator_camera?;
        let config = &self.renderer.as_ref()?.config;
        let (w, h) = (config.width.max(1), config.height.max(1));
        let scale = HudBatch::new([w, h], self.settings.gui_scale_inputs()).scale;
        let view = horizon_client::gfx::View::screen(yaw, pitch, fov, w as f32 / h as f32, 1024.0);
        let rel = glam::Vec4::new(
            (at[0] - camera[0]) as f32,
            (at[1] - camera[1]) as f32,
            (at[2] - camera[2]) as f32,
            1.0,
        );
        let clip = view.view_proj(glam::Mat4::IDENTITY) * rel;
        if !clip.w.is_finite() || clip.w <= 0.0 {
            return None;
        }
        let (x, y) = (clip.x / clip.w, clip.y / clip.w);
        Some([
            (x * 0.5 + 0.5) * w as f32 / scale,
            (0.5 - y * 0.5) * h as f32 / scale,
        ])
    }
}
