//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_to_curve.cc` (upstream 7d892b4e).
//! Mesh to Curve: poly splines from mesh edges or face loops.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_to_curve.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Mesh to Curve"];
pub const UI_DESCRIPTION: &str = "Generate a curve from a mesh";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshToCurve", "GeometryNodeMeshToCurve"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_TO_CURVE"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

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
    PropertyDef { name: "mode", kind: "enum", default_value: "EDGES", items: "EDGES,FACES" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to convert to curves" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve", identifier: "Curve", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Mode { Edges, Faces }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32; 3]>, pub edges: Vec<[usize; 2]>, pub faces: Vec<Vec<usize>> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spline { pub points: Vec<[f32; 3]>, pub cyclic: bool }
/// EDGES: selected edges are joined into chains (shared vertices continue
/// a spline; branches start new splines). FACES: each selected face loop
/// becomes one cyclic spline. Selection defaults to all.
pub fn execute(mesh: &Mesh, mode: Mode, selection: &[bool]) -> Vec<Spline> {
    let sel = |i: usize| selection.get(i).copied().unwrap_or(true);
    match mode {
        Mode::Faces => mesh.faces.iter().enumerate().filter(|(i, _)| sel(*i))
            .map(|(_, f)| Spline { points: f.iter().map(|&v| mesh.positions[v]).collect(), cyclic: true })
            .collect(),
        Mode::Edges => {
            let mut used = vec![false; mesh.edges.len()];
            let mut splines = Vec::new();
            for start in 0..mesh.edges.len() {
                if used[start] || !sel(start) { continue; }
                used[start] = true;
                let mut chain = vec![mesh.edges[start][0], mesh.edges[start][1]];
                loop { // extend at the tail while a unique continuation exists
                    let tail = *chain.last().unwrap();
                    let next = mesh.edges.iter().enumerate().find(|(i, e)|
                        !used[*i] && sel(*i) && (e[0] == tail || e[1] == tail));
                    match next { Some((i, e)) => { used[i] = true;
                        chain.push(if e[0] == tail { e[1] } else { e[0] }); }
                        None => break }
                }
                let cyclic = chain.len() > 2 && chain.first() == chain.last();
                if cyclic { chain.pop(); }
                splines.push(Spline { points: chain.iter().map(|&v| mesh.positions[v]).collect(), cyclic });
            }
            splines
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
fn quad() -> Mesh { Mesh { positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
        edges: vec![[0,1],[1,2],[2,3],[3,0]], faces: vec![vec![0,1,2,3]] } }
    #[test] fn edges_chain_cyclic() { let s = execute(&quad(), Mode::Edges, &[]);
        assert_eq!(s.len(), 1); assert!(s[0].cyclic); assert_eq!(s[0].points.len(), 4); }
    #[test] fn faces_mode() { let s = execute(&quad(), Mode::Faces, &[true]);
        assert_eq!(s.len(), 1); assert!(s[0].cyclic);
        assert!(execute(&quad(), Mode::Faces, &[false]).is_empty()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
