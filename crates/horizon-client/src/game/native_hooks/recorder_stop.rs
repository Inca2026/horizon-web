#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Stops the recording, which then downloads.
    pub(in crate::game) fn native_recorder_stop(&mut self) {
        self.page_recorder_stop();
    }
}
