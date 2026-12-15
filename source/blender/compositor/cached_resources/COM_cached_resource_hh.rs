//! Base cached-resource types.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_cached_resource.hh";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CachedResource { pub needed: bool }
impl Default for CachedResource { fn default() -> Self { Self { needed: true } } }
impl CachedResource {
    pub fn new() -> Self { Self::default() }
    pub fn mark_needed(&mut self) { self.needed = true; }
    pub fn clear_needed(&mut self) { self.needed = false; }
}
pub trait CachedResourceContainer { fn reset(&mut self); }
/// Shared reset policy: drop resources not needed in the last evaluation,
/// then clear the flag on survivors for the next round of tracking.
pub fn reset_map<K, V>(map: &mut std::collections::HashMap<K, V>,
                       needed: impl Fn(&V) -> bool, clear: impl Fn(&mut V)) {
    map.retain(|_, v| needed(v));
    for v in map.values_mut() { clear(v); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reset_policy() {
        let mut map = std::collections::HashMap::from([
            (1, CachedResource { needed: true }), (2, CachedResource { needed: false })]);
        reset_map(&mut map, |v| v.needed, |v| v.clear_needed());
        assert_eq!(map.len(), 1);
        assert!(!map[&1].needed);
    }
}
