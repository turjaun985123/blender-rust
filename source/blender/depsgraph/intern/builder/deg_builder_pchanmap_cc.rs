//! Implementation of the root pose-channel map.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_pchanmap.cc";
pub const ORIGINAL_LINES: usize = 52;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default)]
pub struct RootPChanMap {
    map: HashMap<String, HashSet<String>>,
}

impl RootPChanMap {
    pub fn print_debug(&self) -> String {
        // Sorted keys keep the dump deterministic (upstream hash-map
        // order was unspecified).
        let mut keys: Vec<&String> = self.map.keys().collect();
        keys.sort();
        let mut out = String::new();
        for key in keys {
            out.push_str(&format!("  {key} : {{ "));
            let mut values: Vec<&String> = self.map[key].iter().collect();
            values.sort();
            for val in values {
                out.push_str(&format!("{val}, "));
            }
            out.push_str("}\n");
        }
        out
    }

    pub fn add_bone(&mut self, bone: &str, root: &str) {
        self.map.entry(bone.to_string()).or_default().insert(root.to_string());
    }

    pub fn has_common_root(&self, bone1: &str, bone2: &str) -> bool {
        let Some(bone1_roots) = self.map.get(bone1) else {
            return false;
        };
        let Some(bone2_roots) = self.map.get(bone2) else {
            return false;
        };
        !bone1_roots.is_disjoint(bone2_roots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiple_roots_per_bone() {
        let mut map = RootPChanMap::default();
        map.add_bone("a", "root1");
        map.add_bone("a", "root2");
        map.add_bone("b", "root2");
        map.add_bone("c", "root3");
        assert!(map.has_common_root("a", "b"));
        assert!(!map.has_common_root("b", "c"));
        assert!(map.has_common_root("a", "a"));
    }
}
