//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/id_map_utils.py`.
//!
//! Module API (2 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/id_map_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy ID data-block traversal omitted; reference-map construction implemented over a stand-in graph";

use std::collections::HashMap;

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('get_id_reference_map', 'get_all_referenced_ids')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("get_id_reference_map", ""),
    ("get_all_referenced_ids", "id, ref_map"),
];

/// Build the reverse reference map: for each referenced id, the set of
/// ids referencing it (mirrors `get_id_reference_map` over
/// (owner, referenced) pairs).
pub fn get_id_reference_map(
    references: &[(&str, &str)],
) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for (owner, referenced) in references {
        let users = map.entry((*referenced).to_string()).or_default();
        if !users.iter().any(|u| u == owner) {
            users.push((*owner).to_string());
        }
    }
    map
}

/// All ids reachable from `roots` through the reference graph
/// (mirrors `get_all_referenced_ids`).
pub fn get_all_referenced_ids(
    roots: &[&str],
    references: &[(&str, &str)],
) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut stack: Vec<String> = roots.iter().map(|r| (*r).to_string()).collect();
    while let Some(current) = stack.pop() {
        if seen.contains(&current) {
            continue;
        }
        seen.push(current.clone());
        for (owner, referenced) in references {
            if *owner == current && !seen.iter().any(|s| s == referenced) {
                stack.push((*referenced).to_string());
            }
        }
    }
    seen.sort();
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_map_and_reachability() {
        let refs = [("Scene", "Cube"), ("Cube", "Material"), ("Light", "Material")];
        let map = get_id_reference_map(&refs);
        assert_eq!(map["Material"], vec!["Cube".to_string(), "Light".to_string()]);
        assert_eq!(
            get_all_referenced_ids(&["Scene"], &refs),
            vec!["Cube".to_string(), "Material".to_string(), "Scene".to_string()]
        );
    }
}
