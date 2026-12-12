#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Starts recording the canvas, the game's sound and, with `mic`, the
    /// microphone; it downloads as `name` when stopped.
    pub(in crate::game) fn native_recorder_start(
        &mut self,
        fps: u32,
        kbps: u32,
        game_volume: f32,
        mic: bool,
        mic_volume: f32,
        name: &str,
    ) {
        self.page_recorder_start(fps, kbps, game_volume, mic, mic_volume, name);
    }
}
