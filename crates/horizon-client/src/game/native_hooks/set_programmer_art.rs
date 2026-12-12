#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Turns the Programmer Art pack on (on top of the others) or off, as
    /// the Resource Packs screen would: kept in options.txt, and the
    /// resources reloaded under the loading overlay. Nothing when it's
    /// already so.
    pub(in crate::game) fn native_set_programmer_art(&mut self, on: bool) {
        if self.native_programmer_art() == on {
            return;
        }
        self.settings
            .resource_packs
            .retain(|id| id != "programmer_art");
        if on {
            self.settings.resource_packs.push("programmer_art".into());
        }
        self.refresh_pack_lists();
        self.settings.save(&Self::options_path());
        self.reload_packs();
    }
}
