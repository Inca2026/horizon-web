#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The local time zone's offset from UTC in milliseconds (0 where it
    /// can't be told).
    pub(in crate::game) fn native_utc_offset_ms(&self) -> i64 {
        self.page_utc_offset_ms()
    }
}
