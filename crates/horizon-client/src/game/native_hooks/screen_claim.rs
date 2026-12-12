use super::*;

impl Game<'_> {
    /// Whether a mod draws `screen` itself (`native_ui_screen`'s ids:
    /// `title` for the title screen's main page, `paused`, `mod`...), asked
    /// once a frame before it's drawn. Set `claimed` and Horizon draws
    /// nothing of it: no buttons, no splash, no logo (the world behind an
    /// in-game screen and its blur still draw). Input still reaches it, so
    /// a mod that claims a screen takes its input in `native_overlay_input`.
    /// Client only.
    pub(in crate::game) fn native_screen_claim(&self, screen: &str, claimed: &mut bool) {
        let _ = (screen, claimed);
    }
}
