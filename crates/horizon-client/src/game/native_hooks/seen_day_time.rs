use super::*;

impl Game<'_> {
    /// The time of day in ticks the player sees: the sky, the sun and moon
    /// and the moon's phase, the light. Arrives as the world's; the world's
    /// own clock and `native_day_time` are unchanged. Client-side.
    pub(in crate::game) fn native_seen_day_time(&self, day_time: &mut i64) {
        let _ = day_time;
    }
    /// The time of day the player sees (`native_seen_day_time`).
    pub(in crate::game) fn seen_day_time(&self) -> i64 {
        let mut day_time = self.view_day_time();
        self.native_seen_day_time(&mut day_time);
        day_time
    }
}
