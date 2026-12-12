use super::*;

impl Game<'_> {
    /// The server's scoreboard sidebar was drawn at `bounds` (`[x, y, w,
    /// h]` in GUI pixels, vanilla's place) on a `screen` (`[w, h]` GUI
    /// pixels): set `scale` (0.25 to 4, about its top right corner) and
    /// then `offset` (GUI pixels) to move it. Called only while a sidebar
    /// shows. Client-side.
    pub(in crate::game) fn native_sidebar_place(
        &self,
        screen: [f32; 2],
        bounds: [f32; 4],
        offset: &mut [f32; 2],
        scale: &mut f32,
    ) {
        let _ = (screen, bounds, offset, scale);
    }
}
