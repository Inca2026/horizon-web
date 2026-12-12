use super::*;

impl Game<'_> {
    /// The player attacked the object `entity` on a server (an end crystal,
    /// a boat or minecart, a painting, an item frame, an armor stand): the
    /// click that sent its attack, after it is sent. Only the server breaks
    /// it; a mod may show that ahead of the server (`native_take_crystal`).
    /// It only hears. Client-side. Bundles need "hooks":
    /// @API:incari_fast_crystal@.
    pub(in crate::game) fn native_object_attacked(&mut self, entity: u32) {
        let _ = entity;
    }
}
