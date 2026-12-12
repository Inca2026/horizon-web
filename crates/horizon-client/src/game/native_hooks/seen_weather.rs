use super::*;

impl Game<'_> {
    /// The rain and thunder levels (0 to 1) the player sees in this frame,
    /// `partial` ticks past the last tick: the sky, the rain and snow, their
    /// fog, splashes and sound. They arrive as the world's (0 outside the
    /// Overworld). The world's own weather, which mobs, crops, lightning and
    /// `native_weather` read, is unchanged. Client-side.
    pub(in crate::game) fn native_seen_weather(
        &self,
        partial: f32,
        rain: &mut f32,
        thunder: &mut f32,
    ) {
        let _ = (partial, rain, thunder);
    }
    /// The weather the player sees (`native_seen_weather`): PvP & HUD's or the
    /// world's (`view_weather`), as a mod changes it, each 0 to 1.
    pub(in crate::game) fn seen_weather(&self, partial: f32) -> (f32, f32) {
        let (mut rain, mut thunder) = self.view_weather(partial);
        self.native_seen_weather(partial, &mut rain, &mut thunder);
        let level = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        (level(rain), level(thunder))
    }
}
