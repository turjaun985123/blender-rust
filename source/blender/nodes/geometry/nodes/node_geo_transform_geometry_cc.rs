//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_transform_geometry.cc` (upstream 7d892b4e).
//! Transform Geometry: components (translation/rotation/scale) or matrix mode applied to all components.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_transform_geometry.cc";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Transform Geometry"];
pub const UI_DESCRIPTION: &str = "Translate, rotate or scale the geometry";
pub const IDNAMES: &[&str] = &["GeometryNodeTransform"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 160;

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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to transform" },
    SocketDef { name: "Mode", identifier: "Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=mode_items", description: "How the transformation is specified" },
    SocketDef { name: "Translation", identifier: "Translation", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "subtype=PROP_TRANSLATION,usage_by_menu=GEO_NODE_TRANSFORM_MODE_COMPONENTS", description: "" },
    SocketDef { name: "Rotation", identifier: "Rotation", socket_type: "Rotation", structure_type: "Single", default_value: "", min: "", max: "", flags: "usage_by_menu=GEO_NODE_TRANSFORM_MODE_COMPONENTS", description: "" },
    SocketDef { name: "Scale", identifier: "Scale", socket_type: "Vector", structure_type: "Single", default_value: "{1, 1, 1}", min: "", max: "", flags: "subtype=PROP_XYZ,usage_by_menu=GEO_NODE_TRANSFORM_MODE_COMPONENTS", description: "" },
    SocketDef { name: "Transform", identifier: "Transform", socket_type: "Matrix", structure_type: "Single", default_value: "", min: "", max: "", flags: "usage_by_menu=GEO_NODE_TRANSFORM_MODE_MATRIX", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Components, Matrix }
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for c in 0..4 { for r in 0..4 {
        out[c][r] = (0..4).map(|k| a[k][r] * b[c][k]).sum();
    } }
    out
}
/// Quaternion (w,x,y,z) to rotation matrix (column-major like float4x4).
pub fn from_quaternion(q: [f32; 4]) -> Mat4 {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y+z*w), 2.0*(x*z-y*w), 0.0],
     [2.0*(x*y-z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z+x*w), 0.0],
     [2.0*(x*z+y*w), 2.0*(y*z-x*w), 1.0-2.0*(x*x+y*y), 0.0],
     [0.0, 0.0, 0.0, 1.0]]
}
pub fn compose(translation: [f32; 3], rotation: [f32; 4], scale: [f32; 3]) -> Mat4 {
    let mut m = from_quaternion(rotation);
    for c in 0..3 { for r in 0..3 { m[c][r] *= scale[c]; } }
    m[3] = [translation[0], translation[1], translation[2], 1.0];
    m
}
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryStandIn { pub transform: Mat4, pub warnings: Vec<&'static str> }
/// Zero scale on any axis and non-finite matrix entries warn upstream;
/// the transform is still applied (composed onto the existing one).
pub fn execute(mut geometry: GeometryStandIn, mode: Mode, translation: [f32; 3],
               rotation: [f32; 4], scale: [f32; 3], matrix: Mat4) -> GeometryStandIn {
    let t = match mode {
        Mode::Components => {
            if scale.iter().any(|&s| s == 0.0) {
                geometry.warnings.push("Scale has a zero component");
            }
            compose(translation, rotation, scale)
        }
        Mode::Matrix => {
            if !matrix.iter().flatten().all(|v| v.is_finite()) {
                geometry.warnings.push("Transform matrix is not finite");
            }
            matrix
        }
    };
    geometry.transform = mul(&t, &geometry.transform);
    geometry
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn components_translate_scale() {
        let g = GeometryStandIn { transform: IDENTITY, warnings: vec![] };
        let out = execute(g, Mode::Components, [1.0, 2.0, 3.0], [1.0, 0.0, 0.0, 0.0],
                          [2.0, 2.0, 2.0], IDENTITY);
        assert_eq!(out.transform[3], [1.0, 2.0, 3.0, 1.0]);
        assert_eq!(out.transform[0][0], 2.0);
        assert!(out.warnings.is_empty());
    }
    #[test] fn zero_scale_warns() {
        let g = GeometryStandIn { transform: IDENTITY, warnings: vec![] };
        let out = execute(g, Mode::Components, [0.0; 3], [1.0, 0.0, 0.0, 0.0],
                          [0.0, 1.0, 1.0], IDENTITY);
        assert_eq!(out.warnings.len(), 1);
    }
}
