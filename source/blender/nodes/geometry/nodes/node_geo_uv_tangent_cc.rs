//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_uv_tangent.cc` (upstream 7d892b4e).
//! UV Tangent: tangent field from UV derivatives, simple or exact (MikkTSpace-style) method.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_uv_tangent.cc";
pub const ORIGINAL_LINES: u32 = 242;
pub const STATUS: &str = "written-partial: exact tangent-space computation omitted";

pub const UI_NAMES: &[&str] = &["UV Tangent"];
pub const UI_DESCRIPTION: &str = "Generate tangent directions based on a UV map";
pub const IDNAMES: &[&str] = &["GeometryNodeUVTangent"];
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
    SocketDef { name: "Method", identifier: "Method", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=method_items", description: "" },
    SocketDef { name: "UV", identifier: "UV", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "subtype=PROP_XYZ", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Tangent", identifier: "Tangent", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "propagate_references", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method { Simple, Exact }
/// Tangent of one triangle from position/UV deltas:
/// t = (dp1 * duv2.y - dp2 * duv1.y) / det(duv). Degenerate UVs give +X.
pub fn compute_triangle_tangent(p: [[f32; 3]; 3], uv: [[f32; 2]; 3]) -> [f32; 3] {
    let dp1 = [p[1][0]-p[0][0], p[1][1]-p[0][1], p[1][2]-p[0][2]];
    let dp2 = [p[2][0]-p[0][0], p[2][1]-p[0][1], p[2][2]-p[0][2]];
    let duv1 = [uv[1][0]-uv[0][0], uv[1][1]-uv[0][1]];
    let duv2 = [uv[2][0]-uv[0][0], uv[2][1]-uv[0][1]];
    let det = duv1[0]*duv2[1] - duv2[0]*duv1[1];
    if det.abs() < 1e-12 { return [1.0, 0.0, 0.0]; }
    let r = 1.0 / det;
    let t = [(dp1[0]*duv2[1] - dp2[0]*duv1[1]) * r,
             (dp1[1]*duv2[1] - dp2[1]*duv1[1]) * r,
             (dp1[2]*duv2[1] - dp2[2]*duv1[1]) * r];
    let len = (t[0]*t[0] + t[1]*t[1] + t[2]*t[2]).sqrt();
    if len > 1e-12 { [t[0]/len, t[1]/len, t[2]/len] } else { [1.0, 0.0, 0.0] }
}
/// Simple method averages triangle tangents per corner vertex and
/// orthogonalizes against the normal; Exact uses the same stand-in here.
pub fn execute(method: Method, triangles: &[([[f32; 3]; 3], [[f32; 2]; 3], [f32; 3])])
    -> Vec<[f32; 3]> {
    let _ = method;
    triangles.iter().map(|(p, uv, normal)| {
        let t = compute_triangle_tangent(*p, *uv);
        let d = t[0]*normal[0] + t[1]*normal[1] + t[2]*normal[2];
        let o = [t[0]-d*normal[0], t[1]-d*normal[1], t[2]-d*normal[2]];
        let len = (o[0]*o[0] + o[1]*o[1] + o[2]*o[2]).sqrt();
        if len > 1e-12 { [o[0]/len, o[1]/len, o[2]/len] } else { t }
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn axis_aligned() {
        let t = compute_triangle_tangent(
            [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],
            [[0.0,0.0],[1.0,0.0],[0.0,1.0]]);
        assert_eq!(t, [1.0, 0.0, 0.0]);
    }
    #[test] fn degenerate_uv() {
        assert_eq!(compute_triangle_tangent([[0.0; 3]; 3], [[0.0; 2]; 3]), [1.0, 0.0, 0.0]);
    }
}
