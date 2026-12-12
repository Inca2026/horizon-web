#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The GUI scale: window pixels per GUI pixel.
    pub(in crate::game) fn native_gui_scale(&self) -> f32 {
        self.ui_gui_scale() as f32
    }
}
