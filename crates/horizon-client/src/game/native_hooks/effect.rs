#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

/// An active effect as a client mod reads it (`native_effect`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeEffect {
    /// Vanilla's without its namespace (`speed`, `poison`), a mod's
    /// `<ns>:<path>`; `mob_effect/<id>` is its icon sprite.
    pub(crate) id: &'static str,
    /// 0 is level I.
    pub(crate) amplifier: i32,
    /// Ticks left; -1 for none.
    pub(crate) duration: i32,
    /// `MobEffect.isBeneficial`.
    pub(crate) beneficial: bool,
}

impl Game<'_> {
    /// The player's active effect `index`, in the order the game keeps
    /// them; None past the last. By index, so a HUD reads them without
    /// allocating.
    pub(in crate::game) fn native_effect(&self, index: usize) -> Option<NativeEffect> {
        let e = self.potions.effects.list.get(index)?;
        let def = horizon_client_core::potions::effect(e.id);
        Some(NativeEffect {
            id: e.id,
            amplifier: e.amplifier,
            duration: e.duration,
            beneficial: def
                .is_some_and(|d| d.category == horizon_client_core::potions::Category::Beneficial),
        })
    }
}
