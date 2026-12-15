//! Rust port of `intern/cycles/graph/node_enum.h`: bidirectional
//! name <-> integer mapping used for enum-typed node sockets.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node_enum.h";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Enum value table. Insertion keeps both directions in sync; inserting
/// an existing name or value overwrites the stale opposite entry so the
/// two maps never disagree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeEnum {
    by_name: HashMap<String, i32>,
    by_value: HashMap<i32, String>,
    order: Vec<String>,
}

impl NodeEnum {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn empty(&self) -> bool {
        self.by_name.is_empty()
    }
    pub fn len(&self) -> usize {
        self.by_name.len()
    }
    pub fn insert(&mut self, name: &str, value: i32) {
        if let Some(old_value) = self.by_name.insert(name.to_string(), value) {
            if old_value != value {
                self.by_value.remove(&old_value);
            }
        } else {
            self.order.push(name.to_string());
        }
        if let Some(old_name) = self.by_value.insert(value, name.to_string()) {
            if old_name != name {
                self.by_name.remove(&old_name);
                self.order.retain(|n| n != &old_name);
            }
        }
    }
    pub fn exists_name(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }
    pub fn exists_value(&self, value: i32) -> bool {
        self.by_value.contains_key(&value)
    }
    /// Lookup by name; `None` where the original would dereference end().
    pub fn value_of(&self, name: &str) -> Option<i32> {
        self.by_name.get(name).copied()
    }
    pub fn name_of(&self, value: i32) -> Option<&str> {
        self.by_value.get(&value).map(String::as_str)
    }
    /// Iteration follows insertion order (deterministic, unlike the
    /// original hash map) over (name, value) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&str, i32)> {
        self.order.iter().filter_map(|n| self.by_name.get(n).map(|v| (n.as_str(), *v)))
    }
    /// Build from a static table, as socket declarations do.
    pub fn from_pairs(pairs: &[(&str, i32)]) -> Self {
        let mut e = Self::new();
        for (name, value) in pairs {
            e.insert(name, *value);
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bidirectional_lookup() {
        let mut e = NodeEnum::from_pairs(&[("NONE", 0), ("LINEAR", 1), ("CUBIC", 2)]);
        assert!(!e.empty());
        assert_eq!(e.value_of("CUBIC"), Some(2));
        assert_eq!(e.name_of(1), Some("LINEAR"));
        assert!(e.exists_name("NONE") && e.exists_value(2));
        assert_eq!(e.value_of("MISSING"), None);
        e.insert("LINEAR", 5);
        assert_eq!(e.name_of(1), None);
        assert_eq!(e.value_of("LINEAR"), Some(5));
        let names: Vec<&str> = e.iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["NONE", "LINEAR", "CUBIC"]);
    }
}
