use super::*;

/// Input as the overlay hears it first (`native_overlay_input`): positions in
/// GUI pixels from the window's top left, buttons in GLFW's numbering (0
/// left, 1 right, 2 middle), keys by the game's own names
/// (`key.keyboard.right.shift`), modifiers in GLFW's bits (shift 1,
/// control 2, alt 4, super 8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NativeInput<'a> {
    Move {
        at: [f32; 2],
    },
    Button {
        button: i32,
        pressed: bool,
        at: [f32; 2],
        modifiers: u32,
    },
    Scroll {
        dx: f32,
        dy: f32,
        at: [f32; 2],
    },
    Key {
        name: &'a str,
        pressed: bool,
        repeat: bool,
        modifiers: u32,
    },
    Text {
        text: &'a str,
    },
}

impl Game<'_> {
    /// Window input before the game sees it, on every screen, the title
    /// screen included: set `consumed` and the game never hears it (a key's
    /// release still reaches the game when its press did). Synthetic input
    /// (the control socket, the pad menu) comes through here too. Client
    /// only.
    pub(in crate::game) fn native_overlay_input(
        &mut self,
        screen: &str,
        input: &NativeInput<'_>,
        consumed: &mut bool,
    ) {
        let _ = (screen, input, consumed);
    }
}
