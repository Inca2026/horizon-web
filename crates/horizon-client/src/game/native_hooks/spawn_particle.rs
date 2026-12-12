#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// A particle of type `kind` (`minecraft:crit`, `witch`, a mod's
    /// `mymod:spark`) at `at` moving `velocity`, for this window only: false
    /// on a server, for a type that needs more than its name (block, dust),
    /// a value that isn't finite, or a point over 32 blocks away.
    pub(in crate::game) fn native_spawn_particle(
        &mut self,
        kind: &str,
        at: [f64; 3],
        velocity: [f64; 3],
    ) -> bool {
        use horizon_client::particles::{ParticleOptions, ParticleType};
        if !self.native_window() || at.iter().chain(&velocity).any(|v| !v.is_finite()) {
            return false;
        }
        let Some(p) = self.native_player() else {
            return false;
        };
        if (at[0] - p.x).powi(2) + (at[1] - p.y).powi(2) + (at[2] - p.z).powi(2) > 1024.0 {
            return false;
        }
        let options = match ParticleType::from_name(kind) {
            Some(ty) => ParticleOptions::simple(ty),
            None if kind.contains(':') && !kind.starts_with("minecraft:") => {
                ParticleOptions::named(kind)
            }
            None => return false,
        };
        self.particles.add(&options, at, velocity);
        true
    }
}
