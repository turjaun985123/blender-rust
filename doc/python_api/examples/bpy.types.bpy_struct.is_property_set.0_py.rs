//! is_property_set documentation: custom-property storage and the ghost argument.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.bpy_struct.is_property_set.0.py";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: bpy_struct runtime property storage (is-set/ghost semantics over a stand-in store)";
use std::collections::BTreeMap;
/// Runtime-defined properties store values as custom properties; a property
/// is "set" when that underlying data exists.
#[derive(Clone, Debug, Default)] pub struct PropertyStore {
    pub values: BTreeMap<String, String>,       // explicitly set values
    pub previous: BTreeMap<String, String>,     // reused from previous execution
    pub skip_save: Vec<String> }                // SKIP_SAVE properties
impl PropertyStore {
    /// `is_property_set(name, ghost)`: ghost=true ignores values reused from
    /// a previous execution; ghost=false counts any existing value. With
    /// SKIP_SAVE the previous value is never reused at all.
    pub fn is_property_set(&self, name: &str, ghost: bool) -> bool {
        if self.values.contains_key(name) { return true; }
        if ghost || self.skip_save.iter().any(|n| n == name) { return false; }
        self.previous.contains_key(name) }
    /// Operator pattern: compute a value only for properties not set.
    pub fn fill_unset(&mut self, name: &str, ghost: bool, compute: impl FnOnce() -> String) {
        if !self.is_property_set(name, ghost) { let v = compute(); self.values.insert(name.into(), v); } }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn ghost_semantics() { let mut store = PropertyStore::default();
        store.previous.insert("smooth".into(), "1.0".into());
        assert!(store.is_property_set("smooth", false));
        assert!(!store.is_property_set("smooth", true));
        store.skip_save.push("smooth".into());
        assert!(!store.is_property_set("smooth", false)); } }
