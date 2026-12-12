#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// Whether a server's dialog shows (`DialogScreen`, its warning or its
    /// waiting screen). Dialogs draw over the screen under them, so
    /// `native_ui_screen` still names that one (`playing`, `paused`...);
    /// the dialog takes the keys and clicks all the same.
    pub(in crate::game) fn native_dialog_open(&self) -> bool {
        self.dialog_open()
    }
}
