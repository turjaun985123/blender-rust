//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_topology_corners_of_face.cc` (upstream 7d892b4e).
//! Corners of Face: corners of a face, weight-sorted.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_topology_corners_of_face.cc";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Corners of Face"];
pub const UI_DESCRIPTION: &str = "Retrieve corners that make up a face";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["CORNERS_OF_FACE"];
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
    SocketDef { name: "Face Index", identifier: "Face Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The face to retrieve data from. Defaults to the face from the context" },
    SocketDef { name: "Weights", identifier: "Weights", socket_type: "Float", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value", description: "Values used to sort the face's corners. Uses indices by default" },
    SocketDef { name: "Sort Index", identifier: "Sort Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "Which of the sorted corners to output. Negative indexing is supported" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Corner Index", identifier: "Corner Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "A corner of the face, chosen by the sort index" },
    SocketDef { name: "Total", identifier: "Total", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The number of corners in the face" },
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

pub fn execute(mesh: &Mesh, face_indices: &[i32], weights: &[f32], sort_indices: &[i32])
    -> (Vec<i32>, Vec<i32>) {
    let mut picked = Vec::new(); let mut totals = Vec::new();
    for (i, &fi) in face_indices.iter().enumerate() {
        let corners: Vec<usize> = if fi >= 0 && (fi as usize) < mesh.faces.len() {
            let start = mesh.face_start(fi as usize);
            (start..start + mesh.faces[fi as usize].len()).collect()
        } else { Vec::new() };
        totals.push(corners.len() as i32);
        let s = sort_indices.get(i).copied().unwrap_or(0);
        picked.push(pick_sorted(&corners, weights, s).map(|c| c as i32).unwrap_or(-1));
    }
    (picked, totals)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn quad_face() { let m=Mesh{vert_count:6,edges:vec![],
        faces:vec![vec![0,1,2],vec![2,3,4,5]]};
        let (p,t)=execute(&m,&[1],&[],&[2]); assert_eq!(p,vec![5]); assert_eq!(t,vec![4]);
        // Negative sort index counts from the end.
        let (p,_)=execute(&m,&[1],&[],&[-1]); assert_eq!(p,vec![6]); }
    #[test] fn weighted() { let m=Mesh{vert_count:3,edges:vec![],faces:vec![vec![0,1,2]]};
        let (p,_)=execute(&m,&[0],&[3.0,1.0,2.0],&[0]); assert_eq!(p,vec![1]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
