//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_topology_edges_of_corner.cc` (upstream 7d892b4e).
//! Edges of Corner: previous/next edge indices around a corner.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_topology_edges_of_corner.cc";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Edges of Corner"];
pub const UI_DESCRIPTION: &str = "Retrieve the edges on both sides of a face corner";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["EDGES_OF_CORNER"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Corner Index", identifier: "Corner Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The corner to retrieve data from. Defaults to the corner from the context" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Next Edge Index", identifier: "Next Edge Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The edge after the corner in the face, in the direction of increasing indices" },
    SocketDef { name: "Previous Edge Index", identifier: "Previous Edge Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The edge before the corner in the face, in the direction of decreasing indices" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub vert_count: usize, pub edges: Vec<[usize;2]>, pub faces: Vec<Vec<usize>> }
impl Mesh {
    pub fn corner_count(&self) -> usize { self.faces.iter().map(|f| f.len()).sum() }
    pub fn corner_vert(&self, corner: usize) -> Option<usize> {
        let mut c = corner;
        for f in &self.faces { if c < f.len() { return Some(f[c]); } c -= f.len(); }
        None
    }
    pub fn corner_face(&self, corner: usize) -> Option<(usize, usize)> {
        let mut c = corner;
        for (fi, f) in self.faces.iter().enumerate() {
            if c < f.len() { return Some((fi, c)); } c -= f.len(); }
        None
    }
    pub fn face_start(&self, face: usize) -> usize {
        self.faces.iter().take(face).map(|f| f.len()).sum() }
}
/// Sort indices by weight (stable); out-of-range sort index wraps modulo
/// the count upstream (negative counts from the end).
pub fn pick_sorted(items: &[usize], weights: &[f32], sort_index: i32) -> Option<usize> {
    if items.is_empty() { return None; }
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| weights.get(items[a]).copied().unwrap_or(0.0)
        .partial_cmp(&weights.get(items[b]).copied().unwrap_or(0.0))
        .unwrap_or(std::cmp::Ordering::Equal));
    let n = items.len() as i32;
    Some(items[order[sort_index.rem_euclid(n) as usize]])
}

/// Next edge connects the corner vertex to the next vertex in its face;
/// previous edge connects the previous vertex to the corner vertex.
/// Missing/invalid corner yields -1 for both.
pub fn execute(mesh: &Mesh, corner_indices: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let find_edge = |a: usize, b: usize| mesh.edges.iter().position(|e|
        (e[0] == a && e[1] == b) || (e[0] == b && e[1] == a)).map(|i| i as i32).unwrap_or(-1);
    let mut next = Vec::new(); let mut prev = Vec::new();
    for &c in corner_indices {
        let pair = if c >= 0 { mesh.corner_face(c as usize) } else { None };
        match pair {
            Some((fi, idx)) => { let f = &mesh.faces[fi]; let n = f.len();
                next.push(find_edge(f[idx], f[(idx + 1) % n]));
                prev.push(find_edge(f[(idx + n - 1) % n], f[idx])); }
            None => { next.push(-1); prev.push(-1); }
        }
    }
    (next, prev)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn quad_corner() { let m=Mesh{vert_count:4,
        edges:vec![[0,1],[1,2],[2,3],[3,0]],faces:vec![vec![0,1,2,3]]};
        let (n,p)=execute(&m,&[1,9]); assert_eq!(n,vec![1,-1]); assert_eq!(p,vec![0,-1]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 1);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
