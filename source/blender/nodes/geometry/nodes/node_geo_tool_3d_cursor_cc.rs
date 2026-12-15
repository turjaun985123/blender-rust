//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tool_3d_cursor.cc` (upstream 7d892b4e).
//! 3D Cursor (tool): cursor location/rotation transformed into object space.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tool_3d_cursor.cc";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["3D Cursor"];
pub const UI_DESCRIPTION: &str = "The scene's 3D cursor location and rotation";
pub const IDNAMES: &[&str] = &["GeometryNodeTool3DCursor"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];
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

];

pub const INPUTS: &[SocketDef] = &[
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Location", identifier: "Location", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "subtype=PROP_TRANSLATION", description: "" },
    SocketDef { name: "Rotation", identifier: "Rotation", socket_type: "Rotation", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub type Mat4 = [[f32; 4]; 4];
pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [m[0][0]*p[0] + m[1][0]*p[1] + m[2][0]*p[2] + m[3][0],
     m[0][1]*p[0] + m[1][1]*p[1] + m[2][1]*p[2] + m[3][1],
     m[0][2]*p[0] + m[1][2]*p[1] + m[2][2]*p[2] + m[3][2]]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorStandIn {
    pub location_global: [f32; 3],
    /// Quaternion (w, x, y, z) in world space.
    pub rotation_global: [f32; 4],
}
/// Location = world-to-object * cursor location; rotation is premultiplied
/// by the world-to-object rotation quaternion (stand-in: passed in).
pub fn execute(cursor: CursorStandIn, world_to_object: &Mat4,
               world_to_object_quat: [f32; 4]) -> ([f32; 3], [f32; 4]) {
    let location = transform_point(world_to_object, cursor.location_global);
    let (a, b) = (world_to_object_quat, cursor.rotation_global);
    let rotation = [
        a[0]*b[0] - a[1]*b[1] - a[2]*b[2] - a[3]*b[3],
        a[0]*b[1] + a[1]*b[0] + a[2]*b[3] - a[3]*b[2],
        a[0]*b[2] - a[1]*b[3] + a[2]*b[0] + a[3]*b[1],
        a[0]*b[3] + a[1]*b[2] - a[2]*b[1] + a[3]*b[0],
    ];
    (location, rotation)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identity_object() {
        let id = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        let c = CursorStandIn { location_global: [1.0, 2.0, 3.0], rotation_global: [1.0, 0.0, 0.0, 0.0] };
        assert_eq!(execute(c, &id, [1.0, 0.0, 0.0, 0.0]), ([1.0, 2.0, 3.0], [1.0, 0.0, 0.0, 0.0]));
    }
}
