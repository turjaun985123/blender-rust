//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_mesh_normal.cc` (upstream 7d892b4e).
//! Set Mesh Normal: sharpness mode (edge/face sharp + remove custom) or free custom normals.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_mesh_normal.cc";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written-partial: custom-normal domain conversion and sharp-edge propagation into evaluated normals omitted";

pub const UI_NAMES: &[&str] = &["Set Mesh Normal"];
pub const UI_DESCRIPTION: &str = "Store a normal vector for each mesh element";
pub const IDNAMES: &[&str] = &["GeometryNodeSetMeshNormal"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 0;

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
    PropertyDef { name: "mode", kind: "enum", default_value: "SHARPNESS", items: "SHARPNESS,FREE" },
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,CORNER" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to set the custom normals on" },
    SocketDef { name: "Remove Custom", identifier: "Remove Custom", socket_type: "Bool", structure_type: "Single", default_value: "true", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Edge Sharpness", identifier: "Edge Sharpness", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Face Sharpness", identifier: "Face Sharpness", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Custom Normal", identifier: "Custom Normal", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field,subtype=PROP_XYZ", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Sharpness, Free }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Corner }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshStandIn {
    pub edge_sharp: Vec<bool>,
    pub face_sharp: Vec<bool>,
    pub custom_normals: Option<Vec<[f32; 3]>>,
    pub custom_domain: Domain,
}
impl Default for Domain { fn default() -> Self { Self::Point } }
impl Default for Mode { fn default() -> Self { Self::Sharpness } }

pub struct SharpnessInputs<'a> { pub remove_custom: bool, pub edge: &'a [bool], pub face: &'a [bool] }

/// Sharpness mode writes sharp_edge/sharp_face attributes and optionally
/// deletes existing custom normals. Free mode stores normalized custom
/// normals on the chosen domain; zero vectors fall back to +Z. No mesh
/// component upstream reports an info message and passes geometry through.
pub fn execute_sharpness(mut mesh: MeshStandIn, input: SharpnessInputs) -> MeshStandIn {
    for (i, v) in mesh.edge_sharp.iter_mut().enumerate() {
        if let Some(&b) = input.edge.get(i) { *v = b; }
    }
    for (i, v) in mesh.face_sharp.iter_mut().enumerate() {
        if let Some(&b) = input.face.get(i) { *v = b; }
    }
    if input.remove_custom { mesh.custom_normals = None; }
    mesh
}
pub fn execute_free(mut mesh: MeshStandIn, domain: Domain, normals: &[[f32; 3]]) -> MeshStandIn {
    mesh.custom_domain = domain;
    mesh.custom_normals = Some(normals.iter().map(|n| {
        let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
        if len > 1e-8 { [n[0]/len, n[1]/len, n[2]/len] } else { [0.0, 0.0, 1.0] }
    }).collect());
    mesh
}
/// Sockets shown depend on mode: Sharpness shows Remove Custom + sharpness
/// fields, Free shows Custom Normal (domain property only in Free layout).
pub fn visible_inputs(mode: Mode) -> &'static [&'static str] {
    match mode {
        Mode::Sharpness => &["Mesh", "Remove Custom", "Edge Sharpness", "Face Sharpness"],
        Mode::Free => &["Mesh", "Custom Normal"],
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sharpness_removes_custom() {
        let m = MeshStandIn { edge_sharp: vec![false], face_sharp: vec![true],
            custom_normals: Some(vec![[0.0, 0.0, 1.0]]), custom_domain: Domain::Point };
        let out = execute_sharpness(m, SharpnessInputs { remove_custom: true, edge: &[true], face: &[false] });
        assert_eq!(out.edge_sharp, vec![true]);
        assert!(out.custom_normals.is_none());
    }
    #[test] fn free_normalizes() {
        let out = execute_free(MeshStandIn::default(), Domain::Corner, &[[0.0, 3.0, 0.0], [0.0; 3]]);
        assert_eq!(out.custom_normals.unwrap(), vec![[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    }
}
