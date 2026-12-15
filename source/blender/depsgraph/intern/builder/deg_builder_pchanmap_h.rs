//! Map from pose-channel (bone) name to the set of root bones it
//! belongs to; used to decide whether two bones share a root.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_pchanmap.h";
pub const ORIGINAL_LINES: usize = 35;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};

/// Owned-string version of the upstream borrowed-string map, so
/// lifetimes are not the caller's problem.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RootPChanMap {
    map: BTreeMap<String, BTreeSet<String>>,
}

impl RootPChanMap {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_bone(&mut self, bone: &str, root: &str) {
        self.map.entry(bone.to_string()).or_default().insert(root.to_string());
    }
    pub fn has_common_root(&self, bone1: &str, bone2: &str) -> bool {
        let (Some(a), Some(b)) = (self.map.get(bone1), self.map.get(bone2)) else {
            return false;
        };
        a.intersection(b).next().is_some()
    }
    pub fn roots_of(&self, bone: &str) -> Option<&BTreeSet<String>> {
        self.map.get(bone)
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    /// Debug rendering, one `bone : { root, }` line per entry.
    pub fn print_debug(&self) -> String {
        let mut out = String::new();
        for (key, values) in &self.map {
            out.push_str(&format!("  {key} : {{ "));
            for val in values {
                out.push_str(&format!("{val}, "));
            }
            out.push_str("}\n");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_root_detection() {
        let mut map = RootPChanMap::new();
        map.add_bone("arm.L", "spine");
        map.add_bone("arm.R", "spine");
        map.add_bone("leg.L", "hips");
        assert!(map.has_common_root("arm.L", "arm.R"));
        assert!(!map.has_common_root("arm.L", "leg.L"));
        assert!(!map.has_common_root("arm.L", "missing"));
        assert!(!map.has_common_root("missing", "also-missing"));
    }

    #[test]
    fn debug_output_lists_roots() {
        let mut map = RootPChanMap::new();
        map.add_bone("arm.L", "spine");
        assert!(map.print_debug().contains("arm.L : { spine, }"));
    }
}
