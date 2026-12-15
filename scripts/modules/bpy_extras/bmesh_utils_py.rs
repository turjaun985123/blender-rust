//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/bmesh_utils.py`.
//!
//! Module API (2 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/bmesh_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bmesh data access omitted; UV island connectivity implemented over stand-in face/UV lists";

use std::collections::HashMap;

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('bmesh_linked_uv_islands',)"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("match_uv", "face, vert, uv, uv_layer"),
    ("bmesh_linked_uv_islands", "bm, uv_layer"),
];

/// Group faces into UV islands: faces sharing a UV edge (same pair of
/// UV coordinates) belong to one island
/// (mirrors `bmesh_linked_uv_islands` over stand-in data).
/// `face_uvs[i]` is the list of UV coordinate keys for face `i`.
pub fn linked_uv_islands(face_uvs: &[Vec<(i64, i64)>]) -> Vec<Vec<usize>> {
    use std::collections::HashMap as Map;
    let mut edge_to_faces: Map<((i64, i64), (i64, i64)), Vec<usize>> = Map::new();
    for (i, uvs) in face_uvs.iter().enumerate() {
        for k in 0..uvs.len() {
            let (a, b) = (uvs[k], uvs[(k + 1) % uvs.len()]);
            let key = if a < b { (a, b) } else { (b, a) };
            edge_to_faces.entry(key).or_default().push(i);
        }
    }
    let mut seen = vec![false; face_uvs.len()];
    let mut islands = Vec::new();
    for start in 0..face_uvs.len() {
        if seen[start] {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = true;
        let mut island = Vec::new();
        while let Some(face) = stack.pop() {
            island.push(face);
            let uvs = &face_uvs[face];
            for k in 0..uvs.len() {
                let (a, b) = (uvs[k], uvs[(k + 1) % uvs.len()]);
                let key = if a < b { (a, b) } else { (b, a) };
                for &next in edge_to_faces.get(&key).map(Vec::as_slice).unwrap_or(&[]) {
                    if !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }
        island.sort_unstable();
        islands.push(island);
    }
    islands
}

/// Whether two UV coordinates match within tolerance
/// (the comparison at the heart of `match_uv`).
pub fn match_uv(a: (f64, f64), b: (f64, f64), tolerance: f64) -> bool {
    (a.0 - b.0).abs() <= tolerance && (a.1 - b.1).abs() <= tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uv_islands_split_on_seams() {
        let faces = vec![
            vec![(0, 0), (1, 0), (1, 1)],
            vec![(0, 0), (1, 1), (0, 1)],
            vec![(5, 5), (6, 5), (6, 6)],
        ];
        assert_eq!(linked_uv_islands(&faces), vec![vec![0, 1], vec![2]]);
        assert!(match_uv((0.5, 0.5), (0.5001, 0.5), 0.001));
        assert!(!match_uv((0.5, 0.5), (0.6, 0.5), 0.001));
    }
}
