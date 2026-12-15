//! Port of upstream Blender `source/blender/draw/intern/draw_cache_impl_curve.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_curve.cc";
pub const ORIGINAL_LINES: u32 = 938;
pub const STATUS: &str = "written-partial: curve DNA/bevel access via stand-in inputs; counting, flags, cache validity and request routing implemented";

//! Legacy curve batch cache: wire/edit/normal batches, render-data
//! counting, edit-data flags, dirty tagging, grouped generation.

pub const FLAG_SELECT: u8 = 1;
pub const FLAG_ACTIVE_NURB: u8 = 1 << 2;
pub const FLAG_BEZIER_HANDLE: u8 = 1 << 3;
pub const FLAG_EVEN_U_BIT: u8 = 1 << 4;
pub const COLOR_SHIFT: u8 = 5;

pub const CU_DATATYPE_WIRE: i32 = 1 << 0;
pub const CU_DATATYPE_OVERLAY: i32 = 1 << 1;
pub const CU_DATATYPE_NORMAL: i32 = 1 << 2;
pub const CU_DATATYPE_SURFACE: i32 = 1 << 3;
pub const CU_DATATYPE_TEXT_SELECT: i32 = 1 << 4;

#[derive(Clone, Copy, Debug, Default)]
pub struct NurbInput {
    pub is_bezier: bool, // bezt present
    pub is_bpoint: bool, // bp present
    pub pntsu: i32,
    pub pntsv: i32,
    pub resolu: i32,
}

/// Edit overlay vertex/edge counts over all nurbs.
pub fn overlay_verts_edges_len(nurbs: &[NurbInput]) -> (i32, i32) {
    let (mut verts, mut edges) = (0, 0);
    for nu in nurbs {
        if nu.is_bezier {
            verts += nu.pntsu * 3; // point + 2 handles
            edges += 2 * nu.pntsu;
        } else if nu.is_bpoint {
            verts += nu.pntsu * nu.pntsv;
            edges += (nu.pntsu - 1) * nu.pntsv;
            edges += (nu.pntsv - 1) * nu.pntsu;
        }
    }
    (verts, edges)
}

pub fn segments_num(points: i32, cyclic: bool) -> i32 {
    if points <= 1 { 0 } else if cyclic { points } else { points - 1 }
}

/// Evaluated wire counts: (curve_len, vert_len, edge_len).
pub fn eval_wire_len(points_by_curve: &[i32], cyclic: &[bool]) -> (i32, i32, i32) {
    let verts: i32 = points_by_curve.iter().sum();
    let edges: i32 = points_by_curve.iter().zip(cyclic.iter())
        .map(|(p, c)| segments_num(*p, *c)).sum();
    (points_by_curve.len() as i32, verts, edges)
}

/// Normal tick count: every (resolu/16 + 1)-th bevel point.
pub fn normal_len(bevel_counts: &[i32], nurbs: &[NurbInput]) -> i32 {
    bevel_counts.iter().zip(nurbs.iter()).map(|(nr, nu)| {
        let skip = nu.resolu / 16;
        nr / (skip + 1) + i32::from(nr % (skip + 1) != 0)
    }).sum()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveRenderData {
    pub types: i32,
    pub overlay_vert_len: i32,
    pub overlay_edge_len: i32,
    pub wire_curve_len: i32,
    pub wire_vert_len: i32,
    pub wire_edge_len: i32,
    pub normal_len: i32, // edge_len = len*2, vert_len = len*3
    pub has_edit_font: bool,
    pub actnu: i32,
    pub actvert: i32,
}
impl CurveRenderData {
    pub fn overlay_verts_len(&self) -> i32 {
        debug_assert!(self.types & CU_DATATYPE_OVERLAY != 0);
        self.overlay_vert_len
    }
    pub fn wire_edges_len(&self) -> i32 {
        debug_assert!(self.types & CU_DATATYPE_WIRE != 0);
        self.wire_edge_len
    }
    pub fn normal_vert_len(&self) -> i32 { self.normal_len * 3 }
    pub fn normal_edge_len(&self) -> i32 { self.normal_len * 2 }
}

pub const BATCH_FIELDS: &[&str] = &[
    "curves", "curves_viewer_attribute", "edit_edges", "edit_verts", "edit_normals",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveBatchCache {
    pub batches_present: Vec<&'static str>,
    pub is_dirty: bool,
    pub is_editmode: bool,
    pub lastmatch: i32,
}

pub fn cache_valid(cache: Option<&CurveBatchCache>, editnurb: bool, editfont: bool,
                   lastmatch_matches: bool) -> bool {
    let Some(cache) = cache else { return false };
    if cache.is_dirty { return false; }
    if cache.is_editmode != (editnurb || editfont) { return false; }
    if cache.is_editmode && !lastmatch_matches { return false; }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirtyMode { All, Select, Other }

/// Dirty tagging: ALL clears everything; SELECT only edit batches.
pub fn dirty_tag(cache: &mut CurveBatchCache, mode: DirtyMode) {
    match mode {
        DirtyMode::All => {
            cache.batches_present.clear();
            cache.is_dirty = true;
        }
        DirtyMode::Select => {
            cache.batches_present.retain(|b| !matches!(*b, "edit_edges" | "edit_verts"));
        }
        DirtyMode::Other => {}
    }
}

pub fn batch_getter(field: &str) -> Option<&'static str> {
    Some(match field {
        "wire_edge" => "curves",
        "wire_edge_viewer_attribute" => "curves_viewer_attribute",
        "normal_edge" => "edit_normals",
        "edit_edges" => "edit_edges",
        "edit_verts" => "edit_verts",
        _ => return None,
    })
}

/// Edit-data vertex flag byte: select/active/handle/even-U bits plus the
/// handle color id shifted by COLOR_SHIFT.
pub fn vertex_flag(selected: bool, active_nurb: bool, bezier_handle: bool,
                   even_u: bool, color_id: u8) -> u8 {
    let mut flag = color_id << COLOR_SHIFT;
    if selected { flag |= FLAG_SELECT; }
    if active_nurb { flag |= FLAG_ACTIVE_NURB; }
    if bezier_handle { flag |= FLAG_BEZIER_HANDLE; }
    if even_u { flag |= FLAG_EVEN_U_BIT; }
    flag
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateRequestedPlan {
    pub requests: Vec<(&'static str, &'static str)>, // (buffer, prim)
    pub datatype_flags: i32,
}

/// Grouped generation: requested batches pull their VBOs/IBOs and set the
/// render-data datatype flags.
pub fn create_requested_plan(requested: &[&str]) -> CreateRequestedPlan {
    let mut plan = CreateRequestedPlan::default();
    let has = |name: &str| requested.contains(&name);
    if has("curves") {
        plan.requests.push(("ibo.curves_lines", "LINE_STRIP"));
        plan.requests.push(("ordered.curves_pos", "LINE_STRIP"));
    }
    if has("curves_viewer_attribute") {
        plan.requests.push(("ibo.curves_lines", "LINE_STRIP"));
        plan.requests.push(("ordered.curves_pos", "LINE_STRIP"));
        plan.requests.push(("ordered.attr_viewer", "LINE_STRIP"));
    }
    if has("edit_edges") {
        plan.requests.push(("ibo.edit_lines", "LINES"));
        plan.requests.push(("edit.pos", "LINES"));
        plan.requests.push(("edit.data", "LINES"));
    }
    if has("edit_verts") {
        plan.requests.push(("ibo.edit_verts", "POINTS"));
        plan.requests.push(("edit.pos", "POINTS"));
        plan.requests.push(("edit.data", "POINTS"));
    }
    if has("edit_normals") {
        plan.requests.push(("edit.curves_nor", "LINES"));
    }
    let buffers: Vec<&str> = plan.requests.iter().map(|r| r.0).collect();
    if buffers.contains(&"ordered.curves_pos") || buffers.contains(&"ibo.curves_lines") {
        plan.datatype_flags |= CU_DATATYPE_WIRE;
    }
    if buffers.contains(&"ordered.attr_viewer") {
        plan.datatype_flags |= CU_DATATYPE_WIRE | CU_DATATYPE_OVERLAY;
    }
    if buffers.iter().any(|b| b.starts_with("edit.pos") || b.starts_with("edit.data")
                              || b.starts_with("ibo.edit")) {
        plan.datatype_flags |= CU_DATATYPE_OVERLAY;
    }
    if buffers.contains(&"edit.curves_nor") {
        plan.datatype_flags |= CU_DATATYPE_NORMAL;
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn counting() {
        let nurbs = [NurbInput { is_bezier: true, pntsu: 4, resolu: 12, ..Default::default() },
                     NurbInput { is_bpoint: true, pntsu: 3, pntsv: 2, resolu: 32,
                                 ..Default::default() }];
        assert_eq!(overlay_verts_edges_len(&nurbs), (12 + 6, 8 + 4 + 3));
        assert_eq!(eval_wire_len(&[5, 3], &[true, false]), (2, 8, 5 + 2));
        assert_eq!(normal_len(&[10, 10], &nurbs), 10 + (10 / 3 + 1));
    }
    #[test] fn cache_and_flags() {
        let mut cache = CurveBatchCache { batches_present: BATCH_FIELDS.to_vec(),
            is_editmode: true, ..Default::default() };
        assert!(cache_valid(Some(&cache), true, false, true));
        assert!(!cache_valid(Some(&cache), false, false, true));
        dirty_tag(&mut cache, DirtyMode::Select);
        assert_eq!(cache.batches_present.len(), 3);
        assert_eq!(vertex_flag(true, true, false, true, 2),
                   FLAG_SELECT | FLAG_ACTIVE_NURB | FLAG_EVEN_U_BIT | (2 << COLOR_SHIFT));
        let plan = create_requested_plan(&["curves", "edit_normals"]);
        assert_eq!(plan.datatype_flags, CU_DATATYPE_WIRE | CU_DATATYPE_NORMAL);
    }
}
