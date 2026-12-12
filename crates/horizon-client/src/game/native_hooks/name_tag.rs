use super::*;

impl Game<'_> {
    /// A player's name tag as it's drawn (`EntityRenderer.submitNameTag` for an avatar), the
    /// team's prefix, suffix and colours already in: restyle `tag` (the name in a colour, a mark
    /// before it). `who` says whose (UUID where the game knows it). Every frame while the tag
    /// shows. Client-side.
    pub(in crate::game) fn native_name_tag(&self, who: &NativeNameTag<'_>, tag: &mut Text) {
        let _ = (who, tag);
    }
}
