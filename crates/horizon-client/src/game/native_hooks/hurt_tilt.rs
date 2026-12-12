use super::*;

impl Game<'_> {
    /// The damage tilt in this frame (`GameRenderer.bobHurt`'s
    /// `damageTiltStrength`, 0 to 1, the Damage Tilt option): lower it to
    /// tilt the camera less when the player is hurt; 0 is none. Client-side,
    /// read while a world is shown. Bundles need "hooks":
    /// @API:incari_client_hooks@.
    pub(in crate::game) fn native_hurt_tilt(&self, strength: &mut f64) {
        let _ = strength;
    }
}
