//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_subdivision_surface.cc` (upstream 7d892b4e).
//! Subdivision Surface: Catmull-Clark level/creases/limit-surface/quality/UV+boundary smooth.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_subdivision_surface.cc";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written-partial: OpenSubdiv evaluation omitted";

pub const UI_NAMES: &[&str] = &["Subdivision Surface"];
pub const UI_DESCRIPTION: &str = "Divide mesh faces to form a smooth surface, using the Catmull-Clark subdivision method";
pub const IDNAMES: &[&str] = &["GeometryNodeSubdivisionSurface"];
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
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to subdivide" },
    SocketDef { name: "Level", identifier: "Level", socket_type: "Int", structure_type: "Single", default_value: "1", min: "0", max: "6", flags: "", description: "" },
    SocketDef { name: "Edge Crease", identifier: "Edge Crease", socket_type: "Float", structure_type: "Field", default_value: "0.0f", min: "0.0f", max: "1.0f", flags: "evaluated_geometry_field,subtype=PROP_FACTOR", description: "" },
    SocketDef { name: "Vertex Crease", identifier: "Vertex Crease", socket_type: "Float", structure_type: "Field", default_value: "0.0f", min: "0.0f", max: "1.0f", flags: "evaluated_geometry_field,subtype=PROP_FACTOR", description: "" },
    SocketDef { name: "Limit Surface", identifier: "Limit Surface", socket_type: "Bool", structure_type: "Single", default_value: "true", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Quality", identifier: "Quality", socket_type: "Int", structure_type: "Single", default_value: "3", min: "1", max: "10", flags: "", description: "Accuracy of vertex positions, lower value is faster but less precise." },
    SocketDef { name: "UV Smooth", identifier: "UV Smooth", socket_type: "Menu", structure_type: "Single", default_value: "SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES", min: "", max: "", flags: "optional_label,items=rna_enum_subdivision_uv_smooth_items", description: "Controls how smoothing is applied to UVs" },
    SocketDef { name: "Boundary Smooth", identifier: "Boundary Smooth", socket_type: "Menu", structure_type: "Single", default_value: "SUBSURF_BOUNDARY_SMOOTH_ALL", min: "", max: "", flags: "optional_label,items=rna_enum_subdivision_boundary_smooth_items", description: "Controls how open boundaries are smoothed" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvSmooth { None, PreserveCorners, PreserveBoundaries, SmoothAll }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundarySmooth { All, PreserveCorners }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubdivParams {
    pub level: i32,
    pub quality: i32,
    pub limit_surface: bool,
    pub uv_smooth: UvSmooth,
    pub boundary_smooth: BoundarySmooth,
}
#[derive(Clone, Debug, PartialEq)]
pub struct MeshStandIn {
    pub vertex_count: usize,
    pub face_count: usize,
    pub edge_creases: Vec<f32>,
    pub vertex_creases: Vec<f32>,
}
pub struct ExecResult { pub mesh: MeshStandIn, pub error: Option<&'static str> }

/// Level is clamped at 0 below; quality clamped 1..10. Crease fields are
/// written (clamped 0..1) only when not a single zero. Level 0 passes the
/// mesh through; excessive level/face growth errors with default outputs.
/// Face count estimate: each level quadruples quad faces.
pub fn execute(mut mesh: MeshStandIn, params: SubdivParams,
               edge_crease: &[f32], vertex_crease: &[f32]) -> ExecResult {
    let level = params.level.max(0);
    let _quality = params.quality.clamp(1, 10);
    if level > 10 {
        return ExecResult { mesh, error: Some("The subdivision level is too large") };
    }
    let write = |dst: &mut Vec<f32>, src: &[f32]| {
        if src.iter().any(|&v| v != 0.0) {
            *dst = src.iter().map(|v| v.clamp(0.0, 1.0)).collect();
        }
    };
    write(&mut mesh.edge_creases, edge_crease);
    write(&mut mesh.vertex_creases, vertex_crease);
    if level > 0 {
        mesh.face_count = mesh.face_count.saturating_mul(4usize.pow(level as u32));
    }
    ExecResult { mesh, error: None }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn params(level: i32) -> SubdivParams { SubdivParams { level, quality: 3,
        limit_surface: true, uv_smooth: UvSmooth::PreserveBoundaries,
        boundary_smooth: BoundarySmooth::All } }
    #[test] fn level_and_creases() {
        let m = MeshStandIn { vertex_count: 8, face_count: 6,
                              edge_creases: vec![], vertex_creases: vec![] };
        let r = execute(m, params(2), &[2.0], &[0.0]);
        assert_eq!(r.mesh.face_count, 96);
        assert_eq!(r.mesh.edge_creases, vec![1.0]);
        assert!(r.mesh.vertex_creases.is_empty());
    }
    #[test] fn too_large() {
        let m = MeshStandIn { vertex_count: 0, face_count: 1,
                              edge_creases: vec![], vertex_creases: vec![] };
        assert!(execute(m, params(99), &[], &[]).error.is_some());
    }
}
