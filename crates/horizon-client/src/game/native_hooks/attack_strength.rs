#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The attack cooldown, 0 just after a swing to 1 charged
    /// (`Player.getAttackStrengthScale(0.5)`), for a mod's own indicator.
    /// API @API:incari_client_hooks@.
    pub(in crate::game) fn native_attack_strength(&self) -> f32 {
        self.attack_strength_scale()
    }
}
