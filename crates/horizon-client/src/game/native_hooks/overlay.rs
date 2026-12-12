use super::*;

impl Game<'_> {
    /// Draws over everything of the game's in this frame, the title screen,
    /// the HUD and every screen included (toasts, the debug overlay and the
    /// frame graph go on top): a mod's own menus and screens. `screen` is
    /// `native_ui_screen`'s id, `mouse` the pointer in GUI pixels. Client
    /// only.
    pub(in crate::game) fn native_overlay(
        &mut self,
        batch: &mut HudBatch,
        screen: &str,
        mouse: [f32; 2],
    ) {
        let _ = (batch, screen, mouse);
    }
}
