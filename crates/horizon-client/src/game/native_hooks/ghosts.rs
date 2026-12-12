use super::*;

/// What a mod draws as ghost blocks this frame (`native_ghosts`): the box
/// they're in and how they look. Horizon then asks for each section's
/// revision (`native_ghost_revision`) and, when one changed, its blocks
/// (`native_ghost_section`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NativeGhosts {
    /// Any number that names what the ghosts are of (a schematic loaded):
    /// a new one drops every kept mesh.
    pub(crate) source: u64,
    /// Lowest block corner, and one past the highest; None for no ghosts.
    pub(crate) bounds: Option<([i32; 3], [i32; 3])>,
    /// 0 (none) to 255 (solid).
    pub(crate) alpha: u8,
    /// Blocks from the camera they're drawn within, at most 128.
    pub(crate) range: u32,
    /// Boxes filled see-through this frame (a mod's highlights), depth-tested;
    /// at most 1024.
    pub(crate) fills: Vec<NativeFill>,
}

/// A ghost block: its place in its section (`y << 8 | z << 4 | x`) and the
/// state drawn there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeGhost {
    pub(crate) at: u16,
    pub(crate) state: BlockStateId,
}

/// A box filled in the world (`NativeGhosts::fills`): corners in world
/// coordinates, ARGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NativeFill {
    pub(crate) min: [f64; 3],
    pub(crate) max: [f64; 3],
    pub(crate) argb: u32,
}

impl Game<'_> {
    /// Ghost blocks to draw this frame: set `ghosts`' box, opacity and
    /// range (and any boxes to fill). Horizon meshes the box's sections
    /// within range from the game's block models, nearest first, keeps each
    /// mesh until its revision changes, and draws them see-through, fully
    /// lit and depth-tested, with the entities' translucent geometry. Called
    /// once a frame while a world is drawn. Client-side.
    pub(in crate::game) fn native_ghosts(&self, ghosts: &mut NativeGhosts) {
        let _ = ghosts;
    }
}
