#![allow(
    dead_code,
    reason = "a fork hook point: native mods' mixins call it, nothing in the game does"
)]
use super::*;

impl Game<'_> {
    /// The state `name` (`minecraft:oak_stairs`) with `properties`, those
    /// left out at the block's defaults. With `strict`, None when a property
    /// doesn't fit the block; without, such a property is left at its
    /// default. None for a block the game hasn't.
    pub(in crate::game) fn native_state_of(
        &self,
        name: &str,
        properties: &[(&str, &str)],
        strict: bool,
    ) -> Option<BlockStateId> {
        let registry = &self.pack.assets.registry;
        let default = registry.default_state(name)?;
        let mut state = registry.state(default)?.clone();
        for (key, value) in properties {
            let fits = state.properties.contains_key(*key)
                && registry.property_values(name, key).contains(value);
            if fits {
                state
                    .properties
                    .insert((*key).to_owned(), (*value).to_owned());
            } else if strict {
                return None;
            }
        }
        registry.id(&state)
    }
}
