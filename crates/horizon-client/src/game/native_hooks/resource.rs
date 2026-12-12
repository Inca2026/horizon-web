#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

/// `path` if it names a resource of the packs' own: relative, plain names,
/// under `assets/`.
pub(super) fn resource_path(path: &str) -> Option<&str> {
    let plain = |p: &str| !p.is_empty() && p != "." && p != ".." && !p.contains('\\');
    (path.starts_with("assets/") && path.split('/').all(plain)).then_some(path)
}

impl Game<'_> {
    /// A file of the active resource packs layered over the game's own
    /// (`assets/minecraft/optifine/sky/world0/sky1.properties`), the top
    /// pack's: what a pack brings that Horizon doesn't read itself. Only
    /// relative paths of plain names under `assets/`. Client-side.
    pub(in crate::game) fn native_resource(&self, path: &str) -> Option<Vec<u8>> {
        resource_path(path)?;
        fs::read(self.options.resources.join(path)).ok()
    }
}
