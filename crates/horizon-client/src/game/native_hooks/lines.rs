use super::*;

/// A line a mod draws in the world (`native_lines`): ends in world
/// coordinates, ARGB, width in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NativeLine {
    pub(crate) start: [f64; 3],
    pub(crate) end: [f64; 3],
    pub(crate) argb: u32,
    pub(crate) width: f32,
}

impl Game<'_> {
    /// Lines to draw in the world in this frame, `partial` ticks past the
    /// last tick: depth-tested, as F3+B's hitboxes. Horizon keeps the ones
    /// within 128 blocks of the player, 0.5 to 4 pixels wide, at most 1024.
    /// Called only while a world is visible. Client-side.
    pub(in crate::game) fn native_lines(&self, partial: f32, lines: &mut Vec<NativeLine>) {
        let _ = (partial, lines);
    }
}
