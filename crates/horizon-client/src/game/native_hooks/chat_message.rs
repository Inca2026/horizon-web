use super::*;

impl Game<'_> {
    /// A chat line as it arrives (`ChatComponent.addMessage`), a player's or the system's,
    /// before it's wrapped: restyle `message`. Once a line. Client-side.
    pub(in crate::game) fn native_chat_message(&self, message: &mut Text) {
        let _ = message;
    }
}
