//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_to_points.cc` (upstream 7d892b4e).
//! Mesh to Points: point cloud from vertices/edges/faces/corners with position+radius fields.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_to_points.cc";
pub const ORIGINAL_LINES: u32 = 289;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Mesh to Points"];
pub const UI_DESCRIPTION: &str = "Generate a point cloud from a mesh's vertices";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshToPoints", "GeometryNodeMeshToPoints"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_TO_POINTS"];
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
    PropertyDef { name: "mode", kind: "enum", default_value: "VERTICES", items: "VERTICES,EDGES,FACES,CORNERS" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh whose elements are converted to points" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Radius", identifier: "Radius", socket_type: "Float", structure_type: "Field", default_value: "0.05f", min: "0.0f", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Mode { Vertices, Edges, Faces, Corners }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32;3]>, pub edges: Vec<[usize;2]>, pub faces: Vec<Vec<usize>> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Points { pub positions: Vec<[f32;3]>, pub radii: Vec<f32>,
                    pub source_indices: Vec<usize> }
fn centroid(mesh: &Mesh, verts: &[usize]) -> [f32;3] {
    let mut s = [0.0;3];
    for &v in verts { for k in 0..3 { s[k] += mesh.positions[v][k]; } }
    let n = verts.len().max(1) as f32; [s[0]/n, s[1]/n, s[2]/n]
}
/// Default position per mode: vertex pos / edge midpoint / face centre /
/// corner vertex pos. Explicit Position field (per source element)
/// overrides; Radius field is sampled per source element (default 0.05
/// upstream socket default). Selection filters source elements; the
/// corner mode selects on corners (face-major order).
pub fn execute(mesh: &Mesh, mode: Mode, selection: &[bool],
               position: Option<&[[f32;3]]>, radius: &[f32]) -> Points {
    let sel = |i: usize| selection.get(i).copied().unwrap_or(true);
    let mut out = Points::default();
    let mut push = |out: &mut Points, src: usize, default_pos: [f32;3]| {
        out.positions.push(position.and_then(|p| p.get(src).copied()).unwrap_or(default_pos));
        out.radii.push(radius.get(src).copied().unwrap_or(0.05));
        out.source_indices.push(src);
    };
    match mode {
        Mode::Vertices => for (i, p) in mesh.positions.iter().enumerate() {
            if sel(i) { push(&mut out, i, *p); } },
        Mode::Edges => for (i, e) in mesh.edges.iter().enumerate() {
            if sel(i) { push(&mut out, i, centroid(mesh, e)); } },
        Mode::Faces => for (i, f) in mesh.faces.iter().enumerate() {
            if sel(i) { push(&mut out, i, centroid(mesh, f)); } },
        Mode::Corners => { let mut c = 0;
            for f in &mesh.faces { for &v in f {
                if sel(c) { push(&mut out, c, mesh.positions[v]); } c += 1; } } },
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
fn quad() -> Mesh { Mesh { positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,2.0,0.0],[0.0,2.0,0.0]],
        edges: vec![[0,1],[1,2]], faces: vec![vec![0,1,2,3]] } }
    #[test] fn modes() {
        assert_eq!(execute(&quad(), Mode::Vertices, &[], None, &[]).positions.len(), 4);
        let e = execute(&quad(), Mode::Edges, &[true,false], None, &[0.1,0.2]);
        assert_eq!(e.positions, vec![[1.0,0.0,0.0]]); assert_eq!(e.radii, vec![0.1]);
        assert_eq!(execute(&quad(), Mode::Faces, &[], None, &[]).positions, vec![[1.0,1.0,0.0]]);
        assert_eq!(execute(&quad(), Mode::Corners, &[], None, &[]).positions.len(), 4); }
    #[test] fn position_override() {
        let p = execute(&quad(), Mode::Vertices, &[true,false,false,false],
                        Some(&[[9.0,9.0,9.0]]), &[]);
        assert_eq!(p.positions, vec![[9.0,9.0,9.0]]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
