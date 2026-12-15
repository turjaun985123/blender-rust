//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_topology_face_of_corner.cc` (upstream 7d892b4e).
//! Face of Corner: face index and index-in-face for each corner.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_topology_face_of_corner.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Face of Corner"];
pub const UI_DESCRIPTION: &str = "Retrieve the face each face corner is part of";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["FACE_OF_CORNER"];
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
    SocketDef { name: "Face Index", identifier: "Face Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The index of the face the corner is a part of" },
    SocketDef { name: "Index in Face", identifier: "Index in Face", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The index of the corner starting from the first corner in the face" },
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

pub fn execute(mesh: &Mesh, corner_indices: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut faces = Vec::new(); let mut in_face = Vec::new();
    for &c in corner_indices {
        match if c >= 0 { mesh.corner_face(c as usize) } else { None } {
            Some((fi, idx)) => { faces.push(fi as i32); in_face.push(idx as i32); }
            None => { faces.push(-1); in_face.push(-1); }
        }
    }
    (faces, in_face)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn lookup() { let m=Mesh{vert_count:6,edges:vec![],
        faces:vec![vec![0,1,2],vec![2,3,4,5]]};
        let (f,i)=execute(&m,&[0,5,99]); assert_eq!(f,vec![0,1,-1]); assert_eq!(i,vec![0,2,-1]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 1);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
