//! Port of upstream Blender `source/blender/draw/intern/draw_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache.cc";
pub const ORIGINAL_LINES: u32 = 654;
pub const STATUS: &str = "written-partial: per-type batch-cache dispatch as routing plans; GPU batch creation in impl files";

//! Common batch-cache API: dispatch by object type to the per-type caches,
//! validation/generation/freeing, wire-data VBO, attribute aliases.

pub const VCLASS_LIGHT_AREA_SHAPE: u32 = 1 << 0;
pub const VCLASS_LIGHT_SPOT_SHAPE: u32 = 1 << 1;
pub const VCLASS_LIGHT_SPOT_BLEND: u32 = 1 << 2;
pub const VCLASS_LIGHT_SPOT_CONE: u32 = 1 << 3;
pub const VCLASS_LIGHT_DIST: u32 = 1 << 4;
pub const VCLASS_CAMERA_FRAME: u32 = 1 << 5;
pub const VCLASS_CAMERA_DIST: u32 = 1 << 6;
pub const VCLASS_CAMERA_VOLUME: u32 = 1 << 7;
pub const VCLASS_SCREENSPACE: u32 = 1 << 8;
pub const VCLASS_SCREENALIGNED: u32 = 1 << 9;
pub const VCLASS_EMPTY_SCALED: u32 = 1 << 10;
pub const VCLASS_EMPTY_AXES: u32 = 1 << 11;
pub const VCLASS_EMPTY_AXES_NAME: u32 = 1 << 12;
pub const VCLASS_EMPTY_AXES_SHADOW: u32 = 1 << 13;
pub const VCLASS_EMPTY_SIZE: u32 = 1 << 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Mesh, CurvesLegacy, Font, Surf, Curves, PointCloud, Volume,
    GreasePencil, Lattice, Other,
}

/// Wire-data VBO: single float attribute "wd", filled with 1.0.
pub fn vertbuf_create_wiredata(vert_len: usize) -> (&'static str, Vec<f32>) {
    ("wd", vec![1.0; vert_len])
}

/// Common-object getters: only meshes have surface/edges; face wireframe
/// also covers pointcloud/gsplat, volume and grease pencil.
pub fn object_batch_route(kind: ObjectKind, getter: &str, is_gsplat: bool) -> Option<&'static str> {
    match getter {
        "all_edges" | "edge_detection" | "loose_edges" | "surface" | "surface_blas"
        | "surface_material" => {
            (kind == ObjectKind::Mesh).then_some("mesh_batch_cache")
        }
        "face_wireframe" => match kind {
            ObjectKind::Mesh => Some("mesh_face_wireframe"),
            ObjectKind::PointCloud => Some(if is_gsplat { "gsplat_dots" } else { "pointcloud_dots" }),
            ObjectKind::Volume => Some("volume_face_wireframe"),
            ObjectKind::GreasePencil => Some("grease_pencil_face_wireframe"),
            _ => None,
        },
        _ => None,
    }
}

/// Mesh getters assert OB_MESH upstream; route name per getter.
pub fn mesh_batch_route(getter: &str) -> Option<&'static str> {
    Some(match getter {
        "all_verts" => "get_all_verts",
        "paint_overlay_verts" => "get_paint_overlay_verts",
        "all_edges" => "get_all_edges",
        "loose_edges" => "get_loose_edges",
        "edge_detection" => "get_edge_detection",
        "surface" => "get_surface",
        "surface_blas" => "get_surface_blas(after surface)",
        "paint_overlay_surface" => "get_paint_overlay_surface",
        "paint_overlay_edges" => "get_paint_overlay_edges",
        "surface_shaded" => "get_surface_shaded",
        "surface_texpaint" => "get_surface_texpaint",
        "surface_texpaint_single" => "get_surface_texpaint_single",
        "surface_vertpaint" => "get_surface_vertpaint",
        "surface_sculptcolors" => "get_surface_sculpt",
        "surface_weights" => "get_surface_weights",
        "surface_mesh_analysis" => "get_edit_mesh_analysis",
        "face_wireframe" => "get_wireframes_face",
        "surface_viewer_attribute" => "get_surface_viewer_attribute",
        _ => return None,
    })
}

pub fn curve_batch_route(kind: ObjectKind, getter: &str) -> Option<&'static str> {
    // Curve, text and surface objects share the legacy curve cache.
    if !matches!(kind, ObjectKind::CurvesLegacy | ObjectKind::Font | ObjectKind::Surf) {
        return None;
    }
    Some(match getter {
        "edge_wire" | "text_edge_wire" | "surf_edge_wire" => "get_wire_edge",
        "edge_wire_viewer_attribute" => "get_wire_edge_viewer_attribute",
        "edge_normal" => "get_normal_edge",
        "edge_overlay" => "get_edit_edges",
        "vert_overlay" => "get_edit_verts",
        _ => return None,
    })
}

pub fn lattice_batch_route(getter: &str, use_weight: bool) -> Option<&'static str> {
    Some(match getter {
        "verts" => "get_all_verts",
        "wire" => if use_weight { "get_all_edges(weight)" } else { "get_all_edges" },
        "vert_overlay" => "get_edit_verts",
        _ => return None,
    })
}

pub fn batch_cache_validate_route(kind: ObjectKind) -> Vec<&'static str> {
    match kind {
        ObjectKind::Mesh => vec!["mesh_validate"],
        ObjectKind::CurvesLegacy | ObjectKind::Font | ObjectKind::Surf => vec!["curve_validate"],
        ObjectKind::Lattice => vec!["lattice_validate"],
        ObjectKind::Curves => vec!["curves_validate"],
        ObjectKind::PointCloud => vec!["pointcloud_validate", "gsplat_validate"],
        ObjectKind::Volume => vec!["volume_validate"],
        ObjectKind::GreasePencil => vec!["grease_pencil_validate"],
        ObjectKind::Other => Vec::new(),
    }
}

pub fn batch_cache_generate_route(kind: ObjectKind) -> Vec<&'static str> {
    match kind {
        ObjectKind::Mesh => vec!["mesh_create_requested"],
        ObjectKind::CurvesLegacy | ObjectKind::Font | ObjectKind::Surf =>
            vec!["curve_create_requested"],
        ObjectKind::Curves => vec!["curves_create_requested"],
        ObjectKind::PointCloud => vec!["pointcloud_create_requested", "gsplat_create_requested"],
        _ => Vec::new(),
    }
}

/// Evaluated mesh-or-curve generation (duplicated logic upstream):
/// mesh objects, legacy curves with evaluated mesh (temporary object-mode
/// shallow copy), or plain legacy curves.
#[derive(Clone, Copy, Debug, Default)]
pub struct EvaluatedGenInput {
    pub kind: Option<ObjectKind>,
    pub has_evaluated_mesh: bool,
    pub is_paint_mode: bool,
    pub is_active_object: bool,
    pub use_hide_faces: bool,
    pub edit_mesh_mode: bool,
    pub object_edit_mode: bool,
}

pub fn generate_evaluated_route(input: &EvaluatedGenInput) -> Option<(&'static str, bool)> {
    // Returns (route, use_hide).
    if input.kind == Some(ObjectKind::Mesh) {
        if !input.has_evaluated_mesh { return None; }
        let use_hide = (input.is_paint_mode && input.is_active_object && input.use_hide_faces)
            || (input.edit_mesh_mode && input.object_edit_mode);
        return Some(("mesh_create_requested", use_hide));
    }
    if input.has_evaluated_mesh {
        return Some(("mesh_create_requested(tmp_object)", false));
    }
    if matches!(input.kind, Some(ObjectKind::CurvesLegacy | ObjectKind::Font | ObjectKind::Surf)) {
        return Some(("curve_create_requested", false));
    }
    None
}

pub fn batch_cache_free_old_route(kind: ObjectKind) -> Vec<&'static str> {
    match kind {
        ObjectKind::Mesh => vec!["mesh_free_old"],
        ObjectKind::Curves => vec!["curves_free_old"],
        ObjectKind::PointCloud => vec!["pointcloud_free_old", "gsplat_free_old"],
        _ => Vec::new(),
    }
}

/// Attribute aliases added to a vertex format for a custom-data layer.
pub fn cdlayer_attr_aliases(base_name: &str, safe_layer_name: &str, is_float2: bool,
                            is_active_render: bool, is_active_layer: bool) -> Vec<String> {
    let mut out = vec![format!("{base_name}{safe_layer_name}"),
                       format!("a{safe_layer_name}")];
    if is_active_render {
        out.push(if is_float2 { "a".to_string() } else { base_name.to_string() });
    }
    if is_active_layer {
        out.push(format!("a{base_name}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn routes() {
        assert_eq!(VCLASS_EMPTY_SIZE, 1 << 14);
        assert_eq!(vertbuf_create_wiredata(3).1, vec![1.0, 1.0, 1.0]);
        assert_eq!(object_batch_route(ObjectKind::Curves, "surface", false), None);
        assert_eq!(object_batch_route(ObjectKind::PointCloud, "face_wireframe", true),
                   Some("gsplat_dots"));
        assert_eq!(batch_cache_validate_route(ObjectKind::PointCloud).len(), 2);
        assert!(batch_cache_generate_route(ObjectKind::Volume).is_empty());
    }
    #[test] fn aliases_and_evaluated() {
        assert_eq!(cdlayer_attr_aliases("uv", "UVMap", true, true, true),
                   vec!["uvUVMap", "aUVMap", "a", "auv"]);
        let input = EvaluatedGenInput { kind: Some(ObjectKind::Font),
            has_evaluated_mesh: true, ..Default::default() };
        assert_eq!(generate_evaluated_route(&input).unwrap().0,
                   "mesh_create_requested(tmp_object)");
    }
}
