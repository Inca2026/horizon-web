use super::*;

impl Game<'_> {
    /// Section `section`'s ghost blocks, while it's meshed (a few sections a
    /// frame at most): push each one; air is none. Client-side.
    pub(in crate::game) fn native_ghost_section(
        &self,
        section: [i32; 3],
        ghosts: &mut Vec<NativeGhost>,
    ) {
        let _ = (section, ghosts);
    }
}
