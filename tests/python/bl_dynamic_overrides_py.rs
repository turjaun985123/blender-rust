//! Rust stand-in conversion of upstream Blender test `tests/python/bl_dynamic_overrides.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_dynamic_overrides.py";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: library linking and RNA dynamic-override storage replaced by path/value stand-ins";

use std::collections::BTreeMap;
/// A dynamic override rule: override vs original values keyed by RNA path.
/// Identifiers encode the full path, so long conflicting paths (e.g. two
/// modifiers both exposing `angle`) stay distinct.
#[derive(Default, Clone)]
pub struct DynamicOverrideRule {
    pub override_values: BTreeMap<String, f64>,
    pub original_values: BTreeMap<String, f64>,
}
impl DynamicOverrideRule {
    pub fn identifier(path: &str) -> String {
        // RNA identifier form: path with separators folded, length preserved
        // enough to distinguish conflicting long paths.
        path.replace(['.', '[', ']'], "_").replace('"', "")
    }
    pub fn add(&mut self, path: &str, original: f64) {
        let id = Self::identifier(path);
        self.original_values.entry(id.clone()).or_insert(original);
        self.override_values.entry(id).or_insert(original);
    }
    pub fn set_override(&mut self, path: &str, value: f64) {
        self.override_values.insert(Self::identifier(path), value);
    }
    pub fn evaluated(&self, path: &str, local: f64) -> f64 {
        self.override_values.get(&Self::identifier(path)).copied().unwrap_or(local)
    }
    pub fn remove(&mut self, path: &str) {
        let id = Self::identifier(path);
        self.override_values.remove(&id); self.original_values.remove(&id);
    }
}
#[derive(Default)]
pub struct Object {
    pub location: [f64;3],
    pub override_library: Option<String>,
    pub rule: Option<DynamicOverrideRule>,
}
impl Object {
    pub fn evaluated_location(&self) -> [f64;3] {
        match &self.rule {
            None => self.location,
            Some(r) => [r.evaluated("location[0]", self.location[0]),
                        r.evaluated("location[1]", self.location[1]),
                        r.evaluated("location[2]", self.location[2])],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_dynamic_override_local() {
        let obj_location = [1.0, 2.0, 3.0];
        let mut obj = Object { location: obj_location, ..Default::default() };
        assert!(obj.override_library.is_none());
        let mut rule = DynamicOverrideRule::default();
        rule.add("location", 0.0);
        // Single property in both value sets initially.
        assert_eq!(rule.override_values.len(), 1);
        assert_eq!(rule.original_values.len(), 1);
        for (i, v) in obj_location.iter().enumerate() {
            rule.add(&format!("location[{i}]"), *v);
        }
        obj.rule = Some(rule);
        assert_eq!(obj.evaluated_location(), obj_location);
        // Editing the override moves only the evaluated object.
        obj.rule.as_mut().unwrap().set_override("location[0]", 9.0);
        assert_eq!(obj.location, obj_location);
        assert_eq!(obj.evaluated_location()[0], 9.0);
        // Duplicate property creation returns nothing / does not duplicate.
        let before = obj.rule.as_ref().unwrap().override_values.len();
        obj.rule.as_mut().unwrap().add("location[0]", 123.0);
        assert_eq!(obj.rule.as_ref().unwrap().override_values.len(), before);
        // Removing the rule restores local values; no library override.
        obj.rule = None;
        assert_eq!(obj.evaluated_location(), obj_location);
        assert!(obj.override_library.is_none());
    }
    #[test] fn test_dynamic_override_long_conflicting_rna_paths() {
        let mod1 = "modifiers[\"Solidify\"].angle";
        let mod2 = "modifiers[\"Bevel\"].angle";
        let (mod1_angle, mod2_angle) = (0.5, 1.25);
        let mod1_angle_override = 2.0;
        assert_ne!(DynamicOverrideRule::identifier(mod1),
                   DynamicOverrideRule::identifier(mod2));
        let mut rule = DynamicOverrideRule::default();
        rule.add("location", 0.0);
        assert_eq!(rule.override_values.len(), 1);
        rule.add(mod1, mod1_angle); rule.add(mod2, mod2_angle);
        assert_eq!(rule.override_values.len(), 3);
        assert_eq!(rule.original_values.len(), 3);
        assert_eq!(rule.evaluated(mod1, mod1_angle), mod1_angle);
        assert_eq!(rule.evaluated(mod2, mod2_angle), mod2_angle);
        assert_ne!(mod1_angle_override, mod1_angle);
        rule.set_override(mod1, mod1_angle_override);
        // Only the first modifier's evaluated angle changes.
        assert_eq!(rule.evaluated(mod1, mod1_angle), mod1_angle_override);
        assert_eq!(rule.evaluated(mod2, mod2_angle), mod2_angle);
        assert_eq!(rule.original_values[&DynamicOverrideRule::identifier(mod1)], mod1_angle);
        assert_eq!(rule.original_values[&DynamicOverrideRule::identifier(mod2)], mod2_angle);
    }
}
