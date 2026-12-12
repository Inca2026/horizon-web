#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Keeps what was drawn into `batch` since vertex `start` inside
    /// `rect` (`[x, y, w, h]` GUI pixels): a scrolled list's rows.
    pub(in crate::game) fn native_clip_since(
        &self,
        batch: &mut HudBatch,
        start: usize,
        rect: [f32; 4],
    ) {
        batch.clip_since(
            start,
            rect[0],
            rect[1],
            rect[0] + rect[2],
            rect[1] + rect[3],
        );
    }
}
