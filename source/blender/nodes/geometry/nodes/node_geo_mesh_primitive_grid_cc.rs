//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_grid.cc` (upstream 7d892b4e).
//! Grid: planar XY mesh with UVs from size and vertex counts.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_grid.cc";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Grid"];
pub const UI_DESCRIPTION: &str = "Generate a planar mesh on the XY plane";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshGrid", "GeometryNodeMeshGrid"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_PRIMITIVE_GRID"];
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
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Size X", identifier: "Size X", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "Side length of the plane in the X direction" },
    SocketDef { name: "Size Y", identifier: "Size Y", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "Side length of the plane in the Y direction" },
    SocketDef { name: "Vertices X", identifier: "Vertices X", socket_type: "Int", structure_type: "Single", default_value: "3", min: "2", max: "1000", flags: "", description: "Number of vertices in the X direction" },
    SocketDef { name: "Vertices Y", identifier: "Vertices Y", socket_type: "Int", structure_type: "Single", default_value: "3", min: "2", max: "1000", flags: "", description: "Number of vertices in the Y direction" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "UV Map", identifier: "UV Map", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridMesh { pub positions: Vec<[f32; 3]>, pub faces: Vec<[usize; 4]>, pub uvs: Vec<[f32; 2]> }
/// Invalid counts (<1) yield no output upstream; counts are clamped to >=2
/// vertices per axis for a face grid, spacing = size/(count-1), centred.
pub fn execute(size_x: f32, size_y: f32, verts_x: i32, verts_y: i32, want_uv: bool) -> Option<GridMesh> {
    if verts_x < 1 || verts_y < 1 { return None; }
    let (nx, ny) = (verts_x.max(2) as usize, verts_y.max(2) as usize);
    let mut m = GridMesh::default();
    for j in 0..ny { for i in 0..nx {
        let (u, v) = (i as f32 / (nx - 1) as f32, j as f32 / (ny - 1) as f32);
        m.positions.push([(u - 0.5) * size_x, (v - 0.5) * size_y, 0.0]);
        if want_uv { m.uvs.push([u, v]); }
    } }
    for j in 0..ny - 1 { for i in 0..nx - 1 {
        let a = j * nx + i;
        m.faces.push([a, a + 1, a + 1 + nx, a + nx]);
    } }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn grid_3x3() { let m = execute(2.0, 1.0, 3, 3, true).unwrap();
        assert_eq!(m.positions.len(), 9); assert_eq!(m.faces.len(), 4);
        assert_eq!(m.positions[0], [-1.0, -0.5, 0.0]); assert_eq!(m.uvs[8], [1.0, 1.0]); }
    #[test] fn invalid_count() { assert!(execute(1.0, 1.0, 0, 3, false).is_none()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
