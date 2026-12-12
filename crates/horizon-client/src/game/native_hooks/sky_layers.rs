use super::*;

impl Game<'_> {
    /// The custom sky's layers in this frame, drawn in order after the sky's
    /// gradient and sunrise, before the sun, moon and stars (OptiFine's
    /// custom skies). `day_time`, `rain` and `thunder` are as the player sees
    /// them (`native_seen_day_time`, `native_seen_weather`), `sun_angle` the
    /// sun's turn in radians. Called only in the Overworld while its sky
    /// draws; Horizon draws at most 32. Client-side.
    pub(in crate::game) fn native_sky_layers(
        &self,
        day_time: i64,
        rain: f32,
        thunder: f32,
        sun_angle: f32,
        layers: &mut Vec<NativeSkyLayer>,
    ) {
        let _ = (day_time, rain, thunder, sun_angle, layers);
    }
}
