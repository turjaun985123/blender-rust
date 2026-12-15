//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_animation.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup_animation.cc";
pub const ORIGINAL_LINES: usize = 99;
pub const STATUS: &str = "written";

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationValueBackup {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
}
impl AnimationValueBackup {
    pub fn new(rna_path: impl Into<String>, array_index: i32, value: f32) -> Self {
        Self { rna_path: rna_path.into(), array_index, value }
    }
}

/// An f-curve targeting a property of an ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FCurveRef {
    pub owner_id: u64,
    pub rna_path: String,
    pub array_index: i32,
}

#[derive(Debug, Clone, Default)]
pub struct AnimationBackup {
    pub need_value_backup: bool,
    pub values_backup: Vec<AnimationValueBackup>,
}
impl AnimationBackup {
    pub fn new(graph_is_active: bool) -> Self {
        let mut backup = Self {
            need_value_backup: !graph_is_active,
            values_backup: Vec::new(),
        };
        backup.reset();
        backup
    }
    pub fn reset(&mut self) {}

    /// Upstream init/restore are disabled with an early return: backing
    /// up animated values preserves them across frame changes but makes
    /// user edits to animated properties impossible. The disabled logic
    /// is kept below as `collect_values`/`apply_values` for when it is
    /// re-enabled.
    pub fn init_from_id(&mut self, _id: u64) {}
    pub fn restore_to_id(&mut self, _id: u64) {}

    /// The (currently unused) collection logic: for each f-curve of this
    /// ID with a non-empty path, resolve and read the property value.
    pub fn collect_values(
        &mut self,
        id: u64,
        fcurves: &[FCurveRef],
        properties: &HashMap<(String, i32), f32>,
    ) {
        for fcurve in fcurves {
            if fcurve.rna_path.is_empty() || fcurve.owner_id != id {
                continue;
            }
            if let Some(value) = properties.get(&(fcurve.rna_path.clone(), fcurve.array_index)) {
                self.values_backup.push(AnimationValueBackup::new(
                    fcurve.rna_path.clone(),
                    fcurve.array_index,
                    *value,
                ));
            }
        }
    }
    /// Write backed-up values back, re-resolving paths after the copy.
    /// Stops at the first unresolvable path, like upstream.
    pub fn apply_values(&self, properties: &mut HashMap<(String, i32), f32>) -> usize {
        let mut written = 0;
        for backup in &self.values_backup {
            let key = (backup.rna_path.clone(), backup.array_index);
            if !properties.contains_key(&key) {
                break;
            }
            properties.insert(key, backup.value);
            written += 1;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_init_restore_are_noops() {
        let mut backup = AnimationBackup::new(false);
        backup.init_from_id(1);
        assert!(backup.values_backup.is_empty());
        backup.restore_to_id(1);
    }
    #[test]
    fn collect_and_apply_logic() {
        let mut properties = HashMap::new();
        properties.insert(("location".to_string(), 0), 3.0);
        let fcurves = vec![
            FCurveRef { owner_id: 1, rna_path: "location".into(), array_index: 0 },
            FCurveRef { owner_id: 2, rna_path: "location".into(), array_index: 0 },
            FCurveRef { owner_id: 1, rna_path: String::new(), array_index: 0 },
        ];
        let mut backup = AnimationBackup::new(true);
        backup.collect_values(1, &fcurves, &properties);
        assert_eq!(backup.values_backup.len(), 1);
        properties.insert(("location".to_string(), 0), 9.0);
        assert_eq!(backup.apply_values(&mut properties), 1);
        assert_eq!(properties[&("location".to_string(), 0)], 3.0);
    }
}
