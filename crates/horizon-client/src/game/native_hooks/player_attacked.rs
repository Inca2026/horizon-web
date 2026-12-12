use super::*;

impl Game<'_> {
    /// The player attacked the mob `entity` of type `kind`
    /// (`minecraft:zombie`) at `pos`: the click that sends the attack on a
    /// server, the blow in the window's own world. It only hears.
    /// Client-side.
    pub(in crate::game) fn native_player_attacked(
        &mut self,
        entity: u32,
        kind: &str,
        pos: [f64; 3],
    ) {
        let _ = (entity, kind, pos);
    }
}
