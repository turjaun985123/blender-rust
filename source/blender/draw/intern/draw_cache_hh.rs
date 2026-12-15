// Port of upstream Blender `source/blender/draw/intern/draw_cache.hh` (commit 7d892b4e).
// Self-contained stand-ins; GPU work is recorded as plans, not executed.
// Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache.hh";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";

// Batch-cache accessor declarations, grouped by object type. Each entry
// names the upstream getter and the batch kind it returns.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LevelOfDetail { Low = 0, Medium = 1, High = 2, Max = 3 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchKind { Batch, BatchSpan, Blas, VertBuf, VolumeGrid }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheAccessor {
    pub name: &'static str,
    pub group: &'static str,
    pub kind: BatchKind,
    /// Span length rule where applicable.
    pub note: &'static str,
}

const fn acc(name: &'static str, group: &'static str) -> CacheAccessor {
    CacheAccessor { name, group, kind: BatchKind::Batch, note: "" }
}

pub const CACHE_ACCESSORS: &[CacheAccessor] = &[
    acc("DRW_cache_object_all_edges_get", "object"),
    acc("DRW_cache_object_edge_detection_get", "object"),
    acc("DRW_cache_object_surface_get", "object"),
    acc("DRW_cache_object_loose_edges_get", "object"),
    CacheAccessor { name: "DRW_cache_object_surface_material_get", group: "object",
                    kind: BatchKind::BatchSpan, note: "per material" },
    acc("DRW_cache_object_face_wireframe_get", "object"),
    CacheAccessor { name: "DRW_cache_object_surface_blas_get", group: "object",
                    kind: BatchKind::Blas, note: "" },
    acc("DRW_cache_mesh_all_verts_get", "mesh"),
    acc("DRW_cache_mesh_paint_overlay_verts_get", "mesh"),
    acc("DRW_cache_mesh_all_edges_get", "mesh"),
    acc("DRW_cache_mesh_loose_edges_get", "mesh"),
    acc("DRW_cache_mesh_edge_detection_get", "mesh"),
    acc("DRW_cache_mesh_surface_get", "mesh"),
    CacheAccessor { name: "DRW_cache_mesh_surface_blas_get", group: "mesh",
                    kind: BatchKind::Blas, note: "" },
    acc("DRW_cache_mesh_paint_overlay_surface_get", "mesh"),
    acc("DRW_cache_mesh_paint_overlay_edges_get", "mesh"),
    CacheAccessor { name: "DRW_cache_mesh_surface_shaded_get", group: "mesh",
                    kind: BatchKind::BatchSpan, note: "len = max(1, totcol)" },
    CacheAccessor { name: "DRW_cache_mesh_surface_texpaint_get", group: "mesh",
                    kind: BatchKind::BatchSpan, note: "len = max(1, totcol)" },
    acc("DRW_cache_mesh_surface_texpaint_single_get", "mesh"),
    acc("DRW_cache_mesh_surface_vertpaint_get", "mesh"),
    acc("DRW_cache_mesh_surface_sculptcolors_get", "mesh"),
    acc("DRW_cache_mesh_surface_weights_get", "mesh"),
    acc("DRW_cache_mesh_surface_mesh_analysis_get", "mesh"),
    acc("DRW_cache_mesh_face_wireframe_get", "mesh"),
    acc("DRW_cache_mesh_surface_viewer_attribute_get", "mesh"),
    acc("DRW_cache_curve_edge_wire_get", "curve"),
    acc("DRW_cache_curve_edge_wire_viewer_attribute_get", "curve"),
    acc("DRW_cache_curve_edge_normal_get", "curve_edit"),
    acc("DRW_cache_curve_edge_overlay_get", "curve_edit"),
    acc("DRW_cache_curve_vert_overlay_get", "curve_edit"),
    acc("DRW_cache_text_edge_wire_get", "text"),
    acc("DRW_cache_surf_edge_wire_get", "surface"),
    acc("DRW_cache_lattice_verts_get", "lattice"),
    acc("DRW_cache_lattice_wire_get", "lattice"),
    acc("DRW_cache_lattice_vert_overlay_get", "lattice"),
    acc("DRW_cache_pointcloud_vert_overlay_get", "pointcloud"),
    acc("DRW_cache_gsplat_vert_overlay_get", "gsplat"),
    acc("DRW_cache_particles_get_hair", "particles"),
    acc("DRW_cache_particles_get_dots", "particles"),
    acc("DRW_cache_particles_get_edit_strands", "particles"),
    acc("DRW_cache_particles_get_edit_inner_points", "particles"),
    acc("DRW_cache_particles_get_edit_tip_points", "particles"),
    CacheAccessor { name: "DRW_volume_batch_cache_get_grid", group: "volume",
                    kind: BatchKind::VolumeGrid, note: "" },
    acc("DRW_cache_volume_face_wireframe_get", "volume"),
    acc("DRW_cache_volume_selection_surface_get", "volume"),
    acc("DRW_cache_grease_pencil_get", "grease_pencil"),
    acc("DRW_cache_grease_pencil_edit_points_get", "grease_pencil"),
    acc("DRW_cache_grease_pencil_edit_lines_get", "grease_pencil"),
    acc("DRW_cache_grease_pencil_edit_handles_get", "grease_pencil"),
    CacheAccessor { name: "DRW_cache_grease_pencil_position_buffer_get",
                    group: "grease_pencil", kind: BatchKind::VertBuf, note: "" },
    CacheAccessor { name: "DRW_cache_grease_pencil_color_buffer_get",
                    group: "grease_pencil", kind: BatchKind::VertBuf, note: "" },
    acc("DRW_cache_grease_pencil_weight_points_get", "grease_pencil"),
    acc("DRW_cache_grease_pencil_weight_lines_get", "grease_pencil"),
    acc("DRW_cache_grease_pencil_face_wireframe_get", "grease_pencil"),
];

pub fn accessors_in_group(group: &str) -> Vec<&'static CacheAccessor> {
    CACHE_ACCESSORS.iter().filter(|a| a.group == group).collect()
}

/// Volume grid cache entry: 3D texture plus space transforms.
#[derive(Clone, Debug, PartialEq)]
pub struct DrwVolumeGrid {
    pub name: String,
    pub has_texture: bool,
    pub texture_to_object: [f32; 16],
    pub object_to_texture: [f32; 16],
    pub object_to_bounds: [f32; 16],
    pub bounds_to_texture: [f32; 16],
}
impl DrwVolumeGrid {
    pub fn identity(name: &str) -> Self {
        let mut m = [0.0f32; 16];
        m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0;
        Self { name: name.to_string(), has_texture: false,
               texture_to_object: m, object_to_texture: m,
               object_to_bounds: m, bounds_to_texture: m }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry() {
        assert_eq!(LevelOfDetail::Max as i32, 3);
        // Upstream "Meshes" section declares exactly 18
        // `DRW_cache_mesh_*_get` accessors (all_verts through
        // surface_viewer_attribute); the registry lists all 18.
        assert_eq!(accessors_in_group("mesh").len(), 18);
        assert!(CACHE_ACCESSORS.iter().any(|a| a.name == "DRW_cache_object_surface_blas_get"
                                            && a.kind == BatchKind::Blas));
        assert_eq!(DrwVolumeGrid::identity("density").texture_to_object[15], 1.0);
    }
}
