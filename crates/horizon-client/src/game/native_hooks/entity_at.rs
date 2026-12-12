#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

/// A mob or another player as a client mod reads it (`native_entity`):
/// its box at the frame's partial tick, where its eyes are and where it
/// looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NativeEntity {
    /// `Entity.getId`.
    pub(crate) id: u32,
    pub(crate) player: bool,
    pub(crate) min: [f64; 3],
    pub(crate) max: [f64; 3],
    pub(crate) eye_y: f64,
    /// Its head's yaw and pitch, in Minecraft's degrees.
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
}

impl Game<'_> {
    /// Mob or other player `index` of those the window knows, at `partial`
    /// ticks past the last tick (none past the last; removed or invisible
    /// ones come back none too, so a mod walks every index up to
    /// `native_entity_count`). By index, so a mod reads them each frame
    /// without allocating.
    pub(in crate::game) fn native_entity_at(
        &self,
        index: usize,
        partial: f32,
    ) -> Option<NativeEntity> {
        let m = self.mobs.get(index)?;
        if m.removed || m.invisible || m.has_effect("minecraft:invisibility") {
            return None;
        }
        let lerp = |a: f64, b: f64| a + f64::from(partial) * (b - a);
        let lerpf = |a: f32, b: f32| a + partial * (b - a);
        let at = [
            lerp(m.previous.x, m.position.x),
            lerp(m.previous.y, m.position.y),
            lerp(m.previous.z, m.position.z),
        ];
        let half = f64::from(m.width()) / 2.0;
        Some(NativeEntity {
            id: m.id,
            player: m.kind.id.trim_start_matches("minecraft:") == "player",
            min: [at[0] - half, at[1], at[2] - half],
            max: [at[0] + half, at[1] + f64::from(m.height()), at[2] + half],
            eye_y: at[1] + m.eye_height(),
            yaw: lerpf(m.previous_head_yaw, m.head_yaw),
            pitch: lerpf(m.previous_head_pitch, m.head_pitch),
        })
    }
}
