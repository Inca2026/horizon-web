#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// A PNG as RGBA pixels: width, height and the rows packed.
    pub(in crate::game) fn native_decode_png(&self, png: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
        horizon_client::hud::decode_bytes(png).ok()
    }
}
