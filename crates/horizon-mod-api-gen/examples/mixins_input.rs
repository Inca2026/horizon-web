//! `mixins_input ROOT`: turn ROOT, a disposable copy of the source, into what an external
//! horizon-mixins `apply --workspace` reads, as the launcher's `prepare_mixins_source` does: the
//! generated module lists written out, and the hook catalog as `native-hooks.json` at its root
//! (the file horizon-mixins resolves named hooks from: `{"hooks":[{name, version, target}]}`).
//! `#[horizon_mod_api_macros::replaceable]` markers are dropped: horizon-mixins refuses an
//! attribute macro it can't expand on a target, and on a plain build the marker does nothing
//! (it gives a function a replacement slot only in the launcher's staged prebuilt game).
//!
//! The catalog refuses a `native-hooks.json` in a tree it builds, so the file must not reach a
//! build: drop it from horizon-mixins' output before compiling it. Never run on a working tree.
use std::path::PathBuf;

fn main() -> Result<(), String> {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: mixins_input ROOT")?;
    let root = std::fs::canonicalize(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    // Read the catalog first: it refuses a tree that already has the file.
    let hooks: Vec<_> = horizon_mod_api_gen::hook_points(&root)?
        .into_iter()
        .map(|hook| {
            serde_json::json!({
                "name": hook.name,
                "version": hook.version,
                "target": hook.target,
            })
        })
        .collect();
    horizon_mod_api_gen::materialize_game_modules(&root)?;
    drop_replaceable_markers(&root.join("crates"))?;
    let catalog = root.join("native-hooks.json");
    let text = serde_json::to_string_pretty(&serde_json::json!({ "hooks": hooks }))
        .map_err(|e| e.to_string())?;
    std::fs::write(&catalog, text).map_err(|e| format!("{}: {e}", catalog.display()))?;
    println!("{} hooks in {}", hooks.len(), catalog.display());
    Ok(())
}

const MARKER: &str = "#[horizon_mod_api_macros::replaceable]";

/// Removes every line that is only [`MARKER`] from the `.rs` files under `dir`.
fn drop_replaceable_markers(dir: &std::path::Path) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            drop_replaceable_markers(&path)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if !text.contains(MARKER) {
                continue;
            }
            let kept: String = text
                .split_inclusive('\n')
                .filter(|line| line.trim() != MARKER)
                .collect();
            std::fs::write(&path, kept).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}
