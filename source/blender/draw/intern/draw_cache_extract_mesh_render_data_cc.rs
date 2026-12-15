//! Port of upstream Blender `source/blender/draw/intern/draw_cache_extract_mesh_render_data.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_extract_mesh_render_data.cc";
pub const ORIGINAL_LINES: u32 = 636;
pub const STATUS: &str = "written-partial: mesh/BMesh data access via stand-in inputs; counting, sorting and domain logic implemented";

//! MeshRenderData construction: loose geometry, material-sorted faces,
//! normals domain, edit-mode original-state mapping.

pub const PARALLEL_GRAIN: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshExtractType { Mesh, BMesh }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalDomain { Point, Face, Corner }

pub fn poly_to_tri_count(faces_num: i32, corners_num: i32) -> i32 {
    corners_num - 2 * faces_num
}

/// Loose counts: indices = loose verts + 2 * loose edges.
pub fn loose_indices_num(loose_verts: i32, loose_edges: i32) -> i32 {
    loose_verts + loose_edges * 2
}

/// Triangles per material from face material indices and face sizes.
/// Hidden faces (when `hide_poly` given) contribute nothing.
pub fn material_tri_counts(material_indices: &[i32], face_sizes: &[i32],
                           materials_num: usize, hide_poly: Option<&[bool]>) -> Vec<i32> {
    let mut counts = vec![0i32; materials_num];
    for (i, &mat) in material_indices.iter().enumerate() {
        if hide_poly.map(|h| h.get(i).copied().unwrap_or(false)).unwrap_or(false) { continue; }
        let tris = (face_sizes.get(i).copied().unwrap_or(0) - 2).max(0);
        if mat >= 0 && (mat as usize) < materials_num { counts[mat as usize] += tris; }
    }
    counts
}

pub fn accumulate_offsets(counts: &[i32]) -> Vec<i32> {
    let mut offsets = Vec::with_capacity(counts.len() + 1);
    let mut sum = 0;
    for c in counts { offsets.push(sum); sum += c; }
    offsets.push(sum);
    offsets
}

pub fn is_single_material(material_tri_starts: &[i32]) -> bool {
    material_tri_starts.windows(2).filter(|w| w[1] > w[0]).count() <= 1
}

#[derive(Clone, Debug, PartialEq)]
pub struct SortedFaceData {
    pub visible_tris_num: i32,
    pub tris_num_by_material: Vec<i32>,
    pub face_tri_offsets: Option<Vec<i32>>,
}

/// Face triangle offsets sorted by material; `None` offsets when a single
/// material and nothing hidden (identity order upstream).
pub fn faces_sorted(material_indices: &[i32], face_sizes: &[i32], materials_num: usize,
                    hide_poly: Option<&[bool]>) -> SortedFaceData {
    let counts = material_tri_counts(material_indices, face_sizes, materials_num, hide_poly);
    let starts = accumulate_offsets(&counts);
    let visible = *starts.last().unwrap_or(&0);
    let single = is_single_material(&starts);
    let has_hide = hide_poly.map(|h| h.iter().any(|v| *v)).unwrap_or(false);
    if single && !has_hide {
        return SortedFaceData { visible_tris_num: visible,
                                tris_num_by_material: counts, face_tri_offsets: None };
    }
    // Running cursor per material slice.
    let mut cursor = starts[..materials_num].to_vec();
    let mut offsets = vec![-1i32; face_sizes.len()];
    for (i, &mat) in material_indices.iter().enumerate() {
        if hide_poly.map(|h| h.get(i).copied().unwrap_or(false)).unwrap_or(false) { continue; }
        let tris = (face_sizes.get(i).copied().unwrap_or(0) - 2).max(0);
        if mat >= 0 && (mat as usize) < materials_num {
            offsets[i] = cursor[mat as usize];
            cursor[mat as usize] += tris;
        }
    }
    SortedFaceData { visible_tris_num: visible, tris_num_by_material: counts,
                     face_tri_offsets: Some(offsets) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanMix { AllTrue, AllFalse, Mixed }
pub fn booleans_mix(values: &[bool]) -> BooleanMix {
    let any_true = values.iter().any(|v| *v);
    let any_false = values.iter().any(|v| !*v);
    match (any_true, any_false) {
        (true, false) => BooleanMix::AllTrue,
        (false, true) | (false, false) => BooleanMix::AllFalse,
        (true, true) => BooleanMix::Mixed,
    }
}

/// BMesh normals domain from custom-normal layers and sharp flags.
pub fn bmesh_normals_domain(totface: i32, custom_normal_vert: bool,
                            custom_normal_face: bool, custom_normal_corner: bool,
                            custom_normal_corner_int16: bool,
                            sharp_faces: &[bool], sharp_edges: &[bool]) -> NormalDomain {
    if totface == 0 { return NormalDomain::Point; }
    if custom_normal_vert { return NormalDomain::Point; }
    if custom_normal_face { return NormalDomain::Face; }
    if custom_normal_corner || custom_normal_corner_int16 { return NormalDomain::Corner; }
    let face_mix = booleans_mix(sharp_faces);
    let edge_mix = booleans_mix(sharp_edges);
    if edge_mix == BooleanMix::AllTrue { return NormalDomain::Face; }
    if edge_mix == BooleanMix::AllFalse && face_mix == BooleanMix::AllFalse {
        return NormalDomain::Point;
    }
    NormalDomain::Corner
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RenderDataInput {
    pub materials_num: i32,
    pub use_hide: bool,
    pub has_original_mesh: bool,
    pub has_edit_mesh: bool,
    pub has_bmesh: bool,
    pub do_final: bool,
    pub do_uvedit: bool,
    pub is_editmode: bool,
    pub is_paint_mode: bool,
    pub eval_orig_map_available: bool,
    pub mesh_is_original_bmesh: bool,
    pub wrapper_is_bmesh: bool,
    pub cage_is_final: bool,
    pub verts_num: i32,
    pub edges_num: i32,
    pub faces_num: i32,
    pub corners_num: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderDataPlan {
    pub extract_type: MeshExtractType,
    pub is_edit_mode: bool,
    pub use_orig_mesh: bool,
    pub use_cage_mesh: bool,
    pub hide_unmapped_edges: bool,
    pub orig_index_layers: bool,
    pub corner_tris_num: i32,
    pub lookup_hide_select: bool,
}

pub fn mesh_render_data_plan(input: &RenderDataInput) -> RenderDataPlan {
    let mut plan = RenderDataPlan {
        extract_type: MeshExtractType::Mesh, is_edit_mode: false,
        use_orig_mesh: false, use_cage_mesh: false, hide_unmapped_edges: false,
        orig_index_layers: false,
        corner_tris_num: poly_to_tri_count(input.faces_num, input.corners_num),
        lookup_hide_select: input.is_editmode || input.is_paint_mode,
    };
    if input.has_original_mesh && input.has_edit_mesh {
        plan.use_orig_mesh = !input.has_bmesh && input.do_uvedit && !input.do_final;
        plan.use_cage_mesh = !plan.use_orig_mesh && !input.do_final;
        if input.eval_orig_map_available { plan.is_edit_mode = true; }
        plan.hide_unmapped_edges = !input.do_final || input.cage_is_final;
        if input.has_bmesh && ((input.mesh_is_original_bmesh && input.wrapper_is_bmesh)
                               || (input.do_uvedit && !input.do_final)) {
            plan.extract_type = MeshExtractType::BMesh;
        } else if input.is_editmode && input.do_final {
            plan.orig_index_layers = true;
        }
    } else if input.is_paint_mode {
        plan.orig_index_layers = true;
    }
    plan
}

/// Active element from selection history (last entry wins).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectKind { Vert, Edge, Face }
pub fn active_from_history(history: &[(SelectKind, i32)], verts_num: i32, edges_num: i32)
    -> (Option<i32>, Option<i32>)
{
    match history.last() {
        Some((SelectKind::Vert, i)) if *i < verts_num => (Some(*i), None),
        Some((SelectKind::Edge, i)) if *i < edges_num => (None, Some(*i)),
        _ => (None, None),
    }
}

pub fn active_color_name(active: Option<&str>, default: Option<&str>) -> Option<String> {
    active.or(default).map(|s| s.to_string())
}

/// Corner-normal update route.
pub fn corner_normals_route(extract_type: MeshExtractType, has_free_custom_normal: bool)
    -> &'static str
{
    match extract_type {
        MeshExtractType::Mesh => "mesh.corner_normals",
        MeshExtractType::BMesh if has_free_custom_normal => "free_custom_normal_direct",
        MeshExtractType::BMesh => "BM_loops_calc_normal_vcos",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorted_faces() {
        // Two quads (2 tris each), materials 1 then 0.
        let sorted = faces_sorted(&[1, 0], &[4, 4], 2, None);
        assert_eq!(sorted.visible_tris_num, 4);
        assert_eq!(sorted.tris_num_by_material, vec![2, 2]);
        assert_eq!(sorted.face_tri_offsets, Some(vec![2, 0]));
        let single = faces_sorted(&[0, 0], &[3, 4], 1, None);
        assert_eq!(single.face_tri_offsets, None);
        assert_eq!(single.visible_tris_num, 3);
        let hidden = faces_sorted(&[0, 0], &[4, 4], 1, Some(&[true, false]));
        assert_eq!(hidden.visible_tris_num, 2);
        assert_eq!(hidden.face_tri_offsets, Some(vec![-1, 0]));
    }
    #[test] fn domains_and_plan() {
        assert_eq!(bmesh_normals_domain(4, false, false, false, false,
                                        &[false], &[true, true]), NormalDomain::Face);
        assert_eq!(bmesh_normals_domain(4, false, false, false, false,
                                        &[false], &[false]), NormalDomain::Point);
        assert_eq!(poly_to_tri_count(6, 24), 12);
        assert_eq!(loose_indices_num(3, 2), 7);
        let input = RenderDataInput { has_original_mesh: true, has_edit_mesh: true,
            has_bmesh: true, do_uvedit: true, do_final: false, faces_num: 1,
            corners_num: 4, ..Default::default() };
        let plan = mesh_render_data_plan(&input);
        assert_eq!(plan.extract_type, MeshExtractType::BMesh);
        assert!(plan.hide_unmapped_edges);
    }
}
