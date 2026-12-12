use super::*;

impl Game<'_> {
    /// The backdrop of the title screen and the screens over it, when
    /// `native_backdrop_claim` claimed it: drawn first into `batch`, under
    /// everything else (a screen's menu blur blurs it). Client only.
    pub(in crate::game) fn native_backdrop(&self, batch: &mut HudBatch) {
        let _ = batch;
    }
}
