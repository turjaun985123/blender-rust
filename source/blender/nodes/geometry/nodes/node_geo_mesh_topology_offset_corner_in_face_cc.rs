//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_topology_offset_corner_in_face.cc` (upstream 7d892b4e).
//! Offset Corner in Face: corner shifted within its face loop.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_topology_offset_corner_in_face.cc";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Offset Corner in Face"];
pub const UI_DESCRIPTION: &str = "Retrieve corners in the same face as another";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["OFFSET_CORNER_IN_FACE"];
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
    SocketDef { name: "Offset", identifier: "Offset", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The number of corners to move around the face before finding the result, circling around the start of the face if necessary" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Corner Index", identifier: "Corner Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The index of the offset corner" },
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

/// Offset wraps around the face (modulo face size, negative allowed).
pub fn execute(mesh: &Mesh, corner_indices: &[i32], offsets: &[i32]) -> Vec<i32> {
    corner_indices.iter().enumerate().map(|(i, &c)| {
        let pair = if c >= 0 { mesh.corner_face(c as usize) } else { None };
        match pair {
            Some((fi, idx)) => { let n = mesh.faces[fi].len() as i32;
                let off = offsets.get(i).copied().unwrap_or(0);
                (mesh.face_start(fi) as i32) + (idx as i32 + off).rem_euclid(n) }
            None => -1,
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn wrap() { let m=Mesh{vert_count:4,edges:vec![],faces:vec![vec![0,1,2,3]]};
        assert_eq!(execute(&m,&[3,0,9],&[1,-1,1]), vec![0,3,-1]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
