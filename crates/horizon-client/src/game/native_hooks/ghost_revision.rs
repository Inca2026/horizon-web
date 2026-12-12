use super::*;

impl Game<'_> {
    /// A number that changes whenever section `section`'s ghosts (section
    /// coordinates, `x >> 4`) might have: the section is meshed again when
    /// it does. Called each frame for each section in range. Client-side.
    pub(in crate::game) fn native_ghost_revision(&self, section: [i32; 3], revision: &mut u64) {
        let _ = (section, revision);
    }
}
