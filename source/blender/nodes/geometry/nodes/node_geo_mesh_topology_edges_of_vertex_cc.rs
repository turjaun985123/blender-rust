//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_topology_edges_of_vertex.cc` (upstream 7d892b4e).
//! Edges of Vertex: edges connected to a vertex, weight-sorted.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_topology_edges_of_vertex.cc";
pub const ORIGINAL_LINES: u32 = 213;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Edges of Vertex"];
pub const UI_DESCRIPTION: &str = "Retrieve the edges connected to each vertex";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["EDGES_OF_VERTEX"];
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
    SocketDef { name: "Vertex Index", identifier: "Vertex Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The vertex to retrieve data from. Defaults to the vertex from the context" },
    SocketDef { name: "Weights", identifier: "Weights", socket_type: "Float", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value", description: "Values used to sort the edges connected to the vertex. Uses indices by default" },
    SocketDef { name: "Sort Index", identifier: "Sort Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "Which of the sorted edges to output. Negative indexing is supported" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Edge Index", identifier: "Edge Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "An edge connected to the face, chosen by the sort index" },
    SocketDef { name: "Total", identifier: "Total", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The number of edges connected to each vertex" },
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

pub fn edges_of_vertex(mesh: &Mesh, vert: usize) -> Vec<usize> {
    mesh.edges.iter().enumerate()
        .filter(|(_, e)| e[0] == vert || e[1] == vert).map(|(i, _)| i).collect()
}
pub fn execute(mesh: &Mesh, vert_indices: &[i32], weights: &[f32], sort_indices: &[i32])
    -> (Vec<i32>, Vec<i32>) {
    let mut picked = Vec::new(); let mut totals = Vec::new();
    for (i, &v) in vert_indices.iter().enumerate() {
        let edges = if v >= 0 { edges_of_vertex(mesh, v as usize) } else { Vec::new() };
        totals.push(edges.len() as i32);
        let s = sort_indices.get(i).copied().unwrap_or(0);
        picked.push(pick_sorted(&edges, weights, s).map(|c| c as i32).unwrap_or(-1));
    }
    (picked, totals)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn fan() { let m=Mesh{vert_count:4,edges:vec![[0,1],[0,2],[0,3],[1,2]],faces:vec![]};
        let (p,t)=execute(&m,&[0],&[],&[2]); assert_eq!(t,vec![3]); assert_eq!(p,vec![2]);
        let (p,t)=execute(&m,&[9],&[],&[0]); assert_eq!(p,vec![-1]); assert_eq!(t,vec![0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
