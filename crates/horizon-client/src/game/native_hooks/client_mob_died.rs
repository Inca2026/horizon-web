use super::*;

impl Game<'_> {
    /// The server says the mob `entity` of type `kind` at `pos` died
    /// (`EntityEvent` DEATH): its death animation starts. Any mob's, not
    /// only the player's victims: a mod keeps the ids it attacked. It only
    /// hears. Client-side. (The fork's `native_mob_died`, renamed: upstream's
    /// `native_mob_died` is the server's `mob_died` hook.)
    pub(in crate::game) fn native_client_mob_died(
        &mut self,
        entity: u32,
        kind: &str,
        pos: [f64; 3],
    ) {
        let _ = (entity, kind, pos);
    }
}
