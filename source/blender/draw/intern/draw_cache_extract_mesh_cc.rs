//! Port of upstream Blender `source/blender/draw/intern/draw_cache_extract_mesh.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_extract_mesh.cc";
pub const ORIGINAL_LINES: u32 = 569;
pub const STATUS: &str = "written-partial: extraction dispatch and dependency logic as plans over buffer-request sets; per-buffer extractors in impl files";

//! Requested-buffer creation for mesh and subdiv caches: filter already
//! built buffers, ensure dependencies, dispatch extractors, store results.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VboType {
    Position, CornerNormal, EdgeFactor, VertexGroupWeight, Uvs, Tangents,
    SculptData, Orco, EditData, EditUvData, EditUvStretchArea, EditUvStretchAngle,
    MeshAnalysis, FaceDotPosition, FaceDotNormal, FaceDotUv, FaceDotEditUvData,
    SkinRoots, IndexVert, IndexEdge, IndexFace, IndexFaceDot,
    Attr(u8), AttrViewer, VertexNormal, PaintOverlayFlag,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IboType {
    Tris, Lines, LinesLoose, Points, FaceDots, LinesPaintMask, LinesAdjacency,
    UvTris, AllUvLines, UvLines, EditUvTris, EditUvLines, EditUvPoints, EditUvFaceDots,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DependencyPlan {
    pub face_normals: bool,
    pub corner_normals: bool,
    pub loose_geom: bool,
}

pub fn ensure_dependency_data(vbos: &BTreeSet<VboType>, ibos: &BTreeSet<IboType>,
                              normals_domain_is_corner: bool,
                              has_custom_normal: bool) -> DependencyPlan {
    let request_face = vbos.contains(&VboType::CornerNormal)
        || vbos.contains(&VboType::FaceDotNormal);
    let request_corner = vbos.contains(&VboType::CornerNormal);
    let force_corner = vbos.contains(&VboType::Tangents);
    DependencyPlan {
        face_normals: request_face,
        corner_normals: (request_corner && normals_domain_is_corner && !has_custom_normal)
            || force_corner,
        loose_geom: ibos.contains(&IboType::Lines) || ibos.contains(&IboType::LinesLoose)
            || ibos.contains(&IboType::Points),
    }
}

/// Simplify-normals only with simplify + simplify-normals render flags and
/// a corner-domain custom-normal attribute present.
pub fn use_normals_simplify(simplify: bool, simplify_normals: bool, has_mesh: bool,
                            custom_normal_corner: bool) -> bool {
    simplify && simplify_normals && has_mesh && custom_normal_corner
}

pub fn ibo_extractor(ibo: IboType) -> &'static str {
    match ibo {
        IboType::Tris => "extract_tris(sorted_faces)",
        IboType::Lines | IboType::LinesLoose => "extract_lines(special)",
        IboType::Points => "extract_points",
        IboType::FaceDots => "extract_face_dots",
        IboType::LinesPaintMask => "extract_lines_paint_mask",
        IboType::LinesAdjacency => "extract_lines_adjacency(is_manifold)",
        IboType::UvTris => "extract_edituv_tris(false)",
        IboType::EditUvTris => "extract_edituv_tris(true)",
        IboType::AllUvLines => "extract_edituv_lines(All)",
        IboType::UvLines => "extract_edituv_lines(Selection)",
        IboType::EditUvLines => "extract_edituv_lines(Edit)",
        IboType::EditUvPoints => "extract_edituv_points",
        IboType::EditUvFaceDots => "extract_edituv_face_dots",
    }
}

/// VBOs extracted on the calling thread first (they may touch caches);
/// the rest run in the parallel phase.
pub fn vbo_extractor(vbo: VboType) -> (&'static str, bool) {
    match vbo {
        VboType::Position => ("extract_positions", true),
        VboType::CornerNormal => ("extract_normals(hq?)", true),
        VboType::VertexNormal => ("extract_vert_normals", true),
        VboType::VertexGroupWeight => ("extract_weights", true),
        VboType::Orco => ("extract_orco", true),
        VboType::AttrViewer => ("extract_attr_viewer", true),
        VboType::Attr(_) => ("extract_attribute(attr_used[i])", true),
        VboType::EdgeFactor => ("extract_edge_factor", false),
        VboType::Uvs => ("extract_uv_maps", false),
        VboType::Tangents => ("extract_tangents(hq?)", false),
        VboType::SculptData => ("extract_sculpt_data", false),
        VboType::EditData => ("extract_edit_data", false),
        VboType::EditUvData => ("extract_edituv_data", false),
        VboType::EditUvStretchArea => ("extract_edituv_stretch_area(tot_area)", false),
        VboType::EditUvStretchAngle => ("extract_edituv_stretch_angle", false),
        VboType::MeshAnalysis => ("extract_mesh_analysis(object_to_world)", false),
        VboType::FaceDotPosition => ("extract_face_dots_position", false),
        VboType::FaceDotNormal => ("extract_face_dot_normals(hq?)", false),
        VboType::FaceDotUv => ("extract_face_dots_uv", false),
        VboType::FaceDotEditUvData => ("extract_face_dots_edituv_data", false),
        VboType::SkinRoots => ("extract_skin_roots", false),
        VboType::IndexVert => ("extract_vert_index", false),
        VboType::IndexEdge => ("extract_edge_index", false),
        VboType::IndexFace => ("extract_face_index", false),
        VboType::IndexFaceDot => ("extract_face_dot_index", false),
        VboType::PaintOverlayFlag => ("extract_paint_overlay_flags", false),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatePlan {
    pub ibos_to_create: Vec<IboType>,
    pub vbos_to_create: Vec<VboType>,
    pub lines_special_case: bool,
    pub ibo_parallel: bool, // BMesh extraction is serial
    pub do_hq_normals: bool,
    pub steps: Vec<&'static str>,
}

pub fn create_requested_plan(existing_vbos: &BTreeSet<VboType>, existing_ibos: &BTreeSet<IboType>,
                             vbo_requests: &[VboType], ibo_requests: &[IboType],
                             is_bmesh: bool, hq_normals_perf: bool,
                             sculpt_hq: bool) -> CreatePlan {
    if vbo_requests.is_empty() && ibo_requests.is_empty() {
        return CreatePlan::default();
    }
    let ibos: Vec<IboType> = ibo_requests.iter().copied()
        .filter(|r| !existing_ibos.contains(r)).collect();
    let vbos: Vec<VboType> = vbo_requests.iter().copied()
        .filter(|r| !existing_vbos.contains(r)).collect();
    if ibos.is_empty() && vbos.is_empty() { return CreatePlan::default(); }
    let lines_special = ibos.contains(&IboType::Lines) || ibos.contains(&IboType::LinesLoose);
    CreatePlan {
        lines_special_case: lines_special,
        ibo_parallel: !is_bmesh,
        do_hq_normals: hq_normals_perf || sculpt_hq,
        steps: vec!["mesh_render_data_create", "ensure_dependency_data",
                    "extract_ibos", "extract_vbos(serial-then-parallel)", "store_buffers"],
        ibos_to_create: ibos,
        vbos_to_create: vbos,
    }
}

pub fn subdiv_vbo_extractor(vbo: VboType) -> Option<&'static str> {
    Some(match vbo {
        VboType::Position => "extract_positions_subdiv",
        VboType::Orco => "extract_orco_subdiv",
        VboType::CornerNormal => "extract_normals_subdiv",
        VboType::VertexNormal => "extract_vert_normals_subdiv",
        VboType::EdgeFactor => "extract_edge_factor_subdiv",
        VboType::EditData => "extract_edit_data_subdiv",
        VboType::Tangents => "extract_tangents_subdiv",
        VboType::IndexVert => "extract_vert_index_subdiv",
        VboType::IndexEdge => "extract_edge_index_subdiv",
        VboType::IndexFace => "extract_face_index_subdiv",
        VboType::VertexGroupWeight => "extract_weights_subdiv",
        VboType::FaceDotPosition | VboType::FaceDotNormal => "extract_face_dots_subdiv(shared)",
        VboType::PaintOverlayFlag => "extract_paint_overlay_flags_subdiv",
        VboType::SculptData => "extract_sculpt_data_subdiv",
        VboType::Uvs => "extract_uv_maps_subdiv(before edituv)",
        VboType::EditUvStretchArea => "extract_edituv_stretch_area_subdiv",
        VboType::EditUvStretchAngle => "extract_edituv_stretch_angle_subdiv",
        VboType::EditUvData => "extract_edituv_data_subdiv",
        VboType::Attr(_) => "extract_attribute_subdiv",
        _ => return None,
    })
}

pub fn subdiv_ibo_extractor(ibo: IboType) -> Option<&'static str> {
    Some(match ibo {
        IboType::Lines | IboType::LinesLoose => "extract_lines_subdiv",
        IboType::Tris => "extract_tris_subdiv",
        IboType::Points => "extract_points_subdiv",
        IboType::FaceDots => "extract_face_dots_subdiv(shared)",
        IboType::LinesPaintMask => "extract_lines_paint_mask_subdiv",
        IboType::LinesAdjacency => "extract_lines_adjacency_subdiv(is_manifold)",
        IboType::AllUvLines => "extract_edituv_lines_subdiv(All)",
        IboType::UvLines => "extract_edituv_lines_subdiv(Selection)",
        IboType::EditUvTris => "extract_edituv_tris_subdiv",
        IboType::EditUvLines => "extract_edituv_lines_subdiv(Edit)",
        IboType::EditUvPoints => "extract_edituv_points_subdiv",
        _ => return None,
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubdivPlan {
    pub steps: Vec<&'static str>,
    pub face_dots_shared_extractor: bool,
    pub gpu_render_bracket: bool,
}

pub fn create_requested_subdiv_plan(vbos: &BTreeSet<VboType>, ibos: &BTreeSet<IboType>)
    -> SubdivPlan
{
    if vbos.is_empty() && ibos.is_empty() { return SubdivPlan::default(); }
    SubdivPlan {
        steps: vec!["GPU_render_begin", "update_corner_normals", "update_loose_geom",
                    "subdivide_loose_geom", "extract_requested", "GPU_render_end"],
        face_dots_shared_extractor: vbos.contains(&VboType::FaceDotNormal)
            || vbos.contains(&VboType::FaceDotPosition) || ibos.contains(&IboType::FaceDots),
        gpu_render_bracket: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filtering() {
        let existing: BTreeSet<VboType> = [VboType::Position].into_iter().collect();
        let plan = create_requested_plan(&existing, &BTreeSet::new(),
            &[VboType::Position, VboType::Uvs], &[IboType::Lines], false, false, false);
        assert_eq!(plan.vbos_to_create, vec![VboType::Uvs]);
        assert!(plan.lines_special_case && plan.ibo_parallel);
        let none = create_requested_plan(&existing, &BTreeSet::new(),
            &[VboType::Position], &[], false, false, false);
        assert!(none.steps.is_empty());
    }
    #[test] fn dependencies() {
        let vbos: BTreeSet<VboType> = [VboType::Tangents].into_iter().collect();
        let dep = ensure_dependency_data(&vbos, &BTreeSet::new(), false, false);
        assert!(dep.corner_normals && !dep.loose_geom);
        assert!(use_normals_simplify(true, true, true, true));
        assert!(!use_normals_simplify(true, false, true, true));
    }
}
