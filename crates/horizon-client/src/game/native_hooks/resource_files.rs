#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The files (names, not folders) in a folder of the active resource
    /// packs layered over the game's own (`assets/minecraft/optifine/sky/world0`),
    /// in name order; none if there's no such folder. Client-side.
    pub(in crate::game) fn native_resource_files(&self, dir: &str) -> Vec<String> {
        if resource_path(dir).is_none() {
            return Vec::new();
        }
        let Ok(entries) = fs::read_dir(self.options.resources.join(dir)) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|e| fs::is_file(e.path()))
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        names
    }
}
