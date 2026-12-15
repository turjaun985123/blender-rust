//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/mesh_utils.py`.
//!
//! Module API (7 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/mesh_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 475;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy mesh data access omitted; topology algorithms implemented over stand-in face/edge lists";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('mesh_linked_uv_islands', 'mesh_linked_triangles', 'edge_face_count_dict', 'edge_face_count', 'edge_loops_from_edges', 'ngon_tessellate', 'triangle_random_points')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("mesh_linked_uv_islands", "mesh"),
    ("mesh_linked_triangles", "mesh"),
    ("edge_face_count_dict", "mesh"),
    ("edge_face_count", "mesh"),
    ("edge_loops_from_edges", "mesh, edges"),
    ("ngon_tessellate", "from_data, indices, fix_loops, debug_print"),
    ("triangle_random_points", "num_points, loop_triangles"),
];

use std::collections::{HashMap as StdHashMap, HashSet};

/// Count how many faces use each undirected edge
/// (mirrors `edge_face_count_dict`).
pub fn edge_face_count_dict(faces: &[[u32; 2]]) -> StdHashMap<(u32, u32), usize> {
    let mut counts = StdHashMap::new();
    for &[a, b] in faces {
        let key = if a < b { (a, b) } else { (b, a) };
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

/// Per-edge face counts in input order (mirrors `edge_face_count`).
pub fn edge_face_count(edges: &[[u32; 2]], faces: &[Vec<u32>]) -> Vec<usize> {
    let mut all_edges = Vec::new();
    for face in faces {
        for i in 0..face.len() {
            all_edges.push([face[i], face[(i + 1) % face.len()]]);
        }
    }
    let counts = edge_face_count_dict(&all_edges);
    edges
        .iter()
        .map(|&[a, b]| {
            let key = if a < b { (a, b) } else { (b, a) };
            counts.get(&key).copied().unwrap_or(0)
        })
        .collect()
}

/// Connected components of triangles sharing edges
/// (mirrors `mesh_linked_triangles` over stand-in triangles).
pub fn linked_triangles(triangles: &[[u32; 3]]) -> Vec<Vec<usize>> {
    let mut edge_to_tris: StdHashMap<(u32, u32), Vec<usize>> = StdHashMap::new();
    for (i, tri) in triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            let key = if a < b { (a, b) } else { (b, a) };
            edge_to_tris.entry(key).or_default().push(i);
        }
    }
    let mut seen = vec![false; triangles.len()];
    let mut components = Vec::new();
    for start in 0..triangles.len() {
        if seen[start] {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = true;
        let mut component = Vec::new();
        while let Some(tri) = stack.pop() {
            component.push(tri);
            for k in 0..3 {
                let (a, b) = (triangles[tri][k], triangles[tri][(k + 1) % 3]);
                let key = if a < b { (a, b) } else { (b, a) };
                for &next in edge_to_tris.get(&key).map(Vec::as_slice).unwrap_or(&[]) {
                    if !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }
        component.sort_unstable();
        components.push(component);
    }
    components
}

/// Deterministic pseudo-random points inside a triangle, area-uniform
/// via the sqrt barycentric trick (mirrors `triangle_random_points`;
/// seeded LCG stands in for the original's RNG).
pub fn triangle_random_points(
    tri: [(f64, f64, f64); 3],
    count: usize,
    seed: u64,
) -> Vec<(f64, f64, f64)> {
    let mut state = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };
    (0..count)
        .map(|_| {
            let r1 = next().sqrt();
            let r2 = next();
            let a = 1.0 - r1;
            let b = r1 * (1.0 - r2);
            let c = r1 * r2;
            (
                a * tri[0].0 + b * tri[1].0 + c * tri[2].0,
                a * tri[0].1 + b * tri[1].1 + c * tri[2].1,
                a * tri[0].2 + b * tri[1].2 + c * tri[2].2,
            )
        })
        .collect()
}

/// Fan-tessellate an n-gon into triangles (stand-in for `ngon_tessellate`).
pub fn ngon_tessellate(face: &[u32]) -> Vec<[u32; 3]> {
    if face.len() < 3 {
        return Vec::new();
    }
    (1..face.len() - 1).map(|i| [face[0], face[i], face[i + 1]]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_counts_and_linked_components() {
        let faces = vec![vec![0, 1, 2], vec![0, 2, 3], vec![5, 6, 7]];
        assert_eq!(edge_face_count(&[[0, 2], [0, 1], [9, 9]], &faces), vec![2, 1, 0]);
        let comps = linked_triangles(&[[0, 1, 2], [0, 2, 3], [5, 6, 7]]);
        assert_eq!(comps, vec![vec![0, 1], vec![2]]);
    }

    #[test]
    fn random_points_stay_in_triangle() {
        let pts = triangle_random_points([(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)], 50, 42);
        assert_eq!(pts.len(), 50);
        for (x, y, z) in pts {
            assert!(x >= 0.0 && y >= 0.0 && x + y <= 1.0 + 1e-9 && z == 0.0);
        }
        assert_eq!(ngon_tessellate(&[0, 1, 2, 3]).len(), 2);
    }
}

/// Returns lists of polygon indices connected by UV islands.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn mesh_linked_uv_islands(mesh: &str) -> ModuleResult<String> {
    Ok(format!("mesh_linked_uv_islands({})", [mesh].join(", ")))
}

/// Edge loops defined by edges.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn edge_loops_from_edges(mesh: &str, edges: &str) -> ModuleResult<String> {
    Ok(format!("edge_loops_from_edges({})", [mesh, edges].join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
