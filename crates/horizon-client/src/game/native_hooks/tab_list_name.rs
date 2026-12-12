use super::*;

impl Game<'_> {
    /// A player's name in the tab list (`PlayerTabOverlay.getNameForDisplay`): restyle `name`.
    /// `local`: the window's own player. Every frame while the list shows. Client-side.
    pub(in crate::game) fn native_tab_list_name(&self, uuid: u128, local: bool, name: &mut Text) {
        let _ = (uuid, local, name);
    }
}
