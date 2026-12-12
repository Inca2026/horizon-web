use super::*;

impl Game<'_> {
    /// A player about to be drawn, once a frame while in view (the other players, and this
    /// window's own in third person and in the inventory's picture), as
    /// `AvatarRenderer.extractRenderState` ends: `look` says who they are and what they wear
    /// (UUID, armour, elytra, the cape's swing), and takes what a mod draws differently on them:
    /// a cape of its own or none (`cape`, `hide_cape`; an elytra matches the cape), a pose over
    /// the model's (`pose`: an emote; armour, sleeves and the cape follow), and the posed parts
    /// for `native_mob_layer` (`parts`, then `BlockEntityDraw::attach`). Nothing is kept: each
    /// frame starts from the game's. A mod hooking it hooks `native_player_render_listened` too.
    /// Client-side.
    pub(in crate::game) fn native_player_look(
        &self,
        player: &MobRender<'_>,
        look: &mut NativePlayerLook<'_>,
    ) {
        let _ = (player, look);
    }
}
