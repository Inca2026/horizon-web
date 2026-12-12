use super::*;

impl Game<'_> {
    /// Whether a mod draws the title screen itself once the game exists. The
    /// startup menu, which shows the title before then, has no mod to draw it:
    /// set `claimed` and it draws black instead of the game's title and
    /// panorama, so they don't flash before the mod's. Client only.
    pub(in crate::game) fn native_startup_title_claim(claimed: &mut bool) {
        let _ = claimed;
    }
}
