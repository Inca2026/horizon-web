use super::*;

impl Game<'_> {
    /// The player used the block at `pos` on a server, with the main hand
    /// if `main_hand`: the click that sent its use as `sequence`, after it
    /// is sent. A mod may show what the server will do ahead of it
    /// (`native_predict_air`); the server's acknowledgement of `sequence`
    /// settles it. It only hears. Client-side. Bundles need "hooks":
    /// @API:incari_fast_crystal@.
    pub(in crate::game) fn native_block_used(
        &mut self,
        pos: [i32; 3],
        main_hand: bool,
        sequence: i32,
    ) {
        let _ = (pos, main_hand, sequence);
    }
}
