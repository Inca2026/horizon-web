#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The key a vanilla mapping (`key.friends`, `key.chat`...) is bound to,
    /// as `options.txt` writes it (`key.keyboard.o`, `key.mouse.left`);
    /// `key.keyboard.unknown` when it's unbound or isn't one.
    pub(in crate::game) fn native_bound_key(&self, mapping: &str) -> &str {
        self.settings.keys.get(mapping)
    }
}
