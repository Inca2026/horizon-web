#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Sets the view as F5 would: 0 first person, 1 behind, 2 in front.
    pub(in crate::game) fn native_set_camera_type(&mut self, kind: u8) {
        self.apply_camera_type(match kind {
            1 => CameraType::ThirdPersonBack,
            2 => CameraType::ThirdPersonFront,
            _ => CameraType::FirstPerson,
        });
    }
}
