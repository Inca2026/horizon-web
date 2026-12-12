use super::*;

impl Game<'_> {
    /// An F2 screenshot was written to `path`. Client only.
    pub(in crate::game) fn native_screenshot_saved(&mut self, path: &std::path::Path) {
        let _ = path;
    }
}
