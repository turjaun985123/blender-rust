//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_uv_unwrap.cc` (upstream 7d892b4e).
//! UV Unwrap: angle-based / minimum-stretch (SLIM) unwrap of selected faces with seams.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_uv_unwrap.cc";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written-partial: ABF/SLIM solver and island packing omitted";

pub const UI_NAMES: &[&str] = &["UV Unwrap"];
pub const UI_DESCRIPTION: &str = "Generate a UV map based on seam edges";
pub const IDNAMES: &[&str] = &["GeometryNodeUVUnwrap"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];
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
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value", description: "Faces to participate in the unwrap operation" },
    SocketDef { name: "Seam", identifier: "Seam", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Margin", identifier: "Margin", socket_type: "Float", structure_type: "Single", default_value: "0.001f", min: "0.0f", max: "1.0f", flags: "", description: "Space between islands" },
    SocketDef { name: "Fill Holes", identifier: "Fill Holes", socket_type: "Bool", structure_type: "Single", default_value: "true", min: "", max: "", flags: "usage_by_menu=\"Method\"_ustr, {GEO_NODE_UV_UNWRAP_METHOD_ANGLE_BASED, GEO_NODE_UV_UNWRAP_METHOD_CONFORMAL}", description: "" },
    SocketDef { name: "Method", identifier: "Method", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=method_items", description: "" },
    SocketDef { name: "Iterations", identifier: "Iterations", socket_type: "Int", structure_type: "Single", default_value: "10", min: "1", max: "", flags: "usage_by_menu=GEO_NODE_UV_UNWRAP_METHOD_MINIMUM_STRETCH", description: "Number of iterations to run the SLIM solver for" },
    SocketDef { name: "No Flip", identifier: "No Flip", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "usage_by_menu=GEO_NODE_UV_UNWRAP_METHOD_MINIMUM_STRETCH", description: "Prevents flipping UVs" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "UV", identifier: "UV", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "propagate_references", description: "UV coordinates between 0 and 1 for each face corner in the selected faces" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method { AngleBased, MinimumStretch }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnwrapParams {
    pub method: Method,
    pub margin: f32,
    pub fill_holes: bool,
    pub iterations: i32, // SLIM only
    pub no_flip: bool,   // SLIM only
}
impl Default for UnwrapParams {
    fn default() -> Self { Self { method: Method::AngleBased, margin: 0.001,
        fill_holes: true, iterations: 10, no_flip: false } }
}
/// Iterations/No Flip sockets are only used by Minimum Stretch;
/// margin is clamped 0..1, iterations at least 1.
pub fn normalized(params: UnwrapParams) -> UnwrapParams {
    UnwrapParams { margin: params.margin.clamp(0.0, 1.0),
                   iterations: params.iterations.max(1), ..params }
}
/// Stand-in unwrap: planar projection of selected face corners normalized
/// into [margin, 1-margin]^2; unselected corners get (0,0). Seam edges
/// would split islands upstream.
pub fn execute(positions: &[[f32; 3]], selection: &[bool],
               params: UnwrapParams) -> Vec<[f32; 3]> {
    let params = normalized(params);
    let selected: Vec<&[f32; 3]> = positions.iter().enumerate()
        .filter(|(i, _)| selection.get(*i).copied().unwrap_or(true))
        .map(|(_, p)| p).collect();
    if selected.is_empty() { return vec![[0.0; 3]; positions.len()]; }
    let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &selected {
        for a in 0..2 { min[a] = min[a].min(p[a]); max[a] = max[a].max(p[a]); }
    }
    let span = [(max[0]-min[0]).max(1e-12), (max[1]-min[1]).max(1e-12)];
    let scale = (1.0 - 2.0 * params.margin) / span[0].max(span[1]);
    positions.iter().enumerate().map(|(i, p)| {
        if selection.get(i).copied().unwrap_or(true) {
            [params.margin + (p[0]-min[0]) * scale,
             params.margin + (p[1]-min[1]) * scale, 0.0]
        } else { [0.0; 3] }
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn normalized_uvs() {
        let uvs = execute(&[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,5.0]],
                          &[true, true, false], UnwrapParams::default());
        assert!((uvs[1][0] - 0.999).abs() < 1e-6);
        assert_eq!(uvs[2], [0.0; 3]);
    }
    #[test] fn params_clamped() {
        let p = normalized(UnwrapParams { margin: 2.0, iterations: 0,
                                          ..UnwrapParams::default() });
        assert_eq!((p.margin, p.iterations), (1.0, 1));
    }
}
