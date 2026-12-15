//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_viewport_transform.cc` (upstream 7d892b4e).
//! Viewport Transform (tool): projection/view matrices and orthographic flag of the 3D viewport.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_viewport_transform.cc";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Viewport Transform"];
pub const UI_DESCRIPTION: &str = "Retrieve the view direction and location of the 3D viewport";
pub const IDNAMES: &[&str] = &["GeometryNodeViewportTransform", "GeometryNodeViewportTransform"];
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
    SocketDef { name: "Projection", identifier: "Projection", socket_type: "Matrix", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "View", identifier: "View", socket_type: "Matrix", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Is Orthographic", identifier: "Is Orthographic", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Whether the viewport is using orthographic projection" },
];

pub type Mat4 = [[f32; 4]; 4];
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for c in 0..4 { for r in 0..4 {
        out[c][r] = (0..4).map(|k| a[k][r] * b[c][k]).sum();
    } }
    out
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportStandIn {
    pub winmat: Mat4,  // projection
    pub viewmat: Mat4, // world-to-view
    pub is_perspective: bool,
}
/// Projection is the window matrix verbatim; View = viewmat *
/// object_to_world (into object space); Is Orthographic = !perspective.
pub fn execute(viewport: ViewportStandIn, object_to_world: &Mat4)
    -> (Mat4, Mat4, bool) {
    (viewport.winmat, mul(&viewport.viewmat, object_to_world),
     !viewport.is_perspective)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view_composition() {
        let id = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        let mut obj = id; obj[3][0] = 4.0;
        let vp = ViewportStandIn { winmat: id, viewmat: id, is_perspective: false };
        let (proj, view, ortho) = execute(vp, &obj);
        assert_eq!(proj, id);
        assert_eq!(view[3][0], 4.0);
        assert!(ortho);
    }
}
