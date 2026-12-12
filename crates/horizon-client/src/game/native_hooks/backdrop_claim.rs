use super::*;

impl Game<'_> {
    /// Whether a mod draws the backdrop of the title screen and the screens
    /// over it itself (`native_backdrop`), asked once a frame: set `claimed`
    /// and Horizon draws no panorama. Client only.
    pub(in crate::game) fn native_backdrop_claim(&self, claimed: &mut bool) {
        let _ = claimed;
    }
}
