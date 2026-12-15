//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_intern.hh`.
//! Internal declarations as stand-in types plus nearest-element helpers.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_intern.hh";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: declaration header; BMesh/SpaceImage types are stand-ins, implementations live in sibling conversions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvSelectMode { Vert, Edge, Face, Island }
#[derive(Clone, Debug, Default)]
pub struct ToolSettings {
    pub uv_select_mode: Option<UvSelectMode>,
    pub sync_selection: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct UvLoop {
    pub vert: usize, pub edge: usize, pub face: usize, pub object: usize,
    pub uv: [f32; 2], pub vert_selected: bool, pub edge_selected: bool,
    pub face_selected: bool, pub face_visible: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct UvNearestHit {
    pub object: Option<usize>, pub face: Option<usize>, pub loop_index: Option<usize>,
    pub dist_sq: f32, pub scale: [f32; 2],
}
impl UvNearestHit {
    pub fn init_dist_px(pixel_size: [f32; 2], dist_px: f32) -> Self {
        Self { object: None, face: None, loop_index: None,
               dist_sq: dist_px * dist_px,
               scale: [1.0 / pixel_size[0].max(1e-9), 1.0 / pixel_size[1].max(1e-9)] }
    }
    pub fn init_max(pixel_size: [f32; 2]) -> Self {
        Self { dist_sq: f32::MAX, ..Self::init_dist_px(pixel_size, 0.0) }
    }
    pub fn init_max_default() -> Self {
        Self { object: None, face: None, loop_index: None,
               dist_sq: f32::MAX, scale: [1.0, 1.0] }
    }
    fn scaled_dist_sq(&self, co: [f32; 2], uv: [f32; 2]) -> f32 {
        let dx = (co[0] - uv[0]) * self.scale[0];
        let dy = (co[1] - uv[1]) * self.scale[1];
        dx * dx + dy * dy
    }
}
pub fn uv_find_nearest_vert(loops: &[UvLoop], co: [f32; 2], penalty: f32,
                            hit: &mut UvNearestHit) -> bool {
    let mut found = false;
    for (i, l) in loops.iter().enumerate() {
        if !l.face_visible { continue; }
        let d = hit.scaled_dist_sq(co, l.uv) + penalty;
        if d < hit.dist_sq {
            hit.dist_sq = d; hit.loop_index = Some(i);
            hit.face = Some(l.face); hit.object = Some(l.object); found = true;
        }
    }
    found
}
pub fn uv_find_nearest_edge(loops: &[UvLoop], co: [f32; 2], penalty: f32,
                            hit: &mut UvNearestHit) -> bool {
    // Loops are face-ordered; each loop starts an edge to the next loop
    // of the same face.
    let mut found = false;
    for i in 0..loops.len() {
        let a = loops[i];
        if !a.face_visible { continue; }
        let next = loops.iter().skip(i + 1).find(|l| l.face == a.face)
            .or_else(|| loops.iter().find(|l| l.face == a.face));
        let b = match next { Some(b) if b.vert != a.vert => *b, _ => continue };
        let ab = [b.uv[0] - a.uv[0], b.uv[1] - a.uv[1]];
        let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
        let t = if len_sq > 0.0 {
            (((co[0] - a.uv[0]) * ab[0] + (co[1] - a.uv[1]) * ab[1]) / len_sq)
                .clamp(0.0, 1.0)
        } else { 0.0 };
        let closest = [a.uv[0] + ab[0] * t, a.uv[1] + ab[1] * t];
        let d = hit.scaled_dist_sq(co, closest) + penalty;
        if d < hit.dist_sq {
            hit.dist_sq = d; hit.loop_index = Some(i);
            hit.face = Some(a.face); hit.object = Some(a.object); found = true;
        }
    }
    found
}
fn point_in_face(loops: &[UvLoop], face: usize, co: [f32; 2]) -> bool {
    let pts: Vec<[f32; 2]> = loops.iter().filter(|l| l.face == face).map(|l| l.uv).collect();
    if pts.len() < 3 { return false; }
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (xi, yi) = (pts[i][0], pts[i][1]);
        let (xj, yj) = (pts[j][0], pts[j][1]);
        if (yi > co[1]) != (yj > co[1])
            && co[0] < (xj - xi) * (co[1] - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}
pub fn uv_find_nearest_face_ex(loops: &[UvLoop], co: [f32; 2],
                               hit: &mut UvNearestHit, only_in_face: bool) -> bool {
    let mut faces: Vec<usize> = Vec::new();
    for l in loops { if l.face_visible && !faces.contains(&l.face) { faces.push(l.face); } }
    let mut found = false;
    for face in faces {
        let pts: Vec<&UvLoop> = loops.iter().filter(|l| l.face == face).collect();
        if only_in_face && !point_in_face(loops, face, co) { continue; }
        let mut center = [0.0f32; 2];
        for l in &pts { center[0] += l.uv[0]; center[1] += l.uv[1]; }
        center[0] /= pts.len() as f32; center[1] /= pts.len() as f32;
        let d = hit.scaled_dist_sq(co, center);
        if d < hit.dist_sq {
            hit.dist_sq = d; hit.face = Some(face);
            hit.object = Some(pts[0].object);
            hit.loop_index = loops.iter().position(|l| l.face == face);
            found = true;
        }
    }
    found
}
pub fn uv_find_nearest_face(loops: &[UvLoop], co: [f32; 2], hit: &mut UvNearestHit) -> bool {
    uv_find_nearest_face_ex(loops, co, hit, false)
}
/// Selection-state queries used by sync/non-sync select logic.
pub fn uvedit_vert_select_get_no_sync(l: &UvLoop) -> bool { l.vert_selected }
pub fn uvedit_edge_select_get_no_sync(l: &UvLoop) -> bool { l.edge_selected }
pub fn uvedit_face_select_get_no_sync(l: &UvLoop) -> bool { l.face_selected }
pub fn uvedit_select_is_any_selected(loops: &[UvLoop]) -> bool {
    loops.iter().any(|l| l.vert_selected || l.edge_selected || l.face_selected)
}
pub fn uvedit_first_selected_uv_from_vertex<'a>(loops: &'a [UvLoop], vert: usize)
    -> Option<&'a [f32; 2]> {
    loops.iter().find(|l| l.vert == vert && l.vert_selected).map(|l| &l.uv)
}
/// Operator registration declarations from the header, by idname.
pub const DECLARED_OPERATORS: &[&str] = &[
    "UV_OT_average_islands_scale", "UV_OT_cube_project", "UV_OT_cylinder_project",
    "UV_OT_project_from_view", "UV_OT_minimize_stretch", "UV_OT_pack_islands",
    "UV_OT_reset", "UV_OT_sphere_project", "UV_OT_unwrap", "UV_OT_rip",
    "UV_OT_stitch", "UV_OT_smart_project", "UV_OT_copy_mirrored_faces",
    "UV_OT_copy", "UV_OT_paste", "UV_OT_shortest_path_pick",
    "UV_OT_shortest_path_select", "UV_OT_select_all", "UV_OT_select",
    "UV_OT_select_loop", "UV_OT_select_edge_ring", "UV_OT_select_linked",
    "UV_OT_select_linked_pick", "UV_OT_select_split", "UV_OT_select_pinned",
    "UV_OT_select_box", "UV_OT_select_lasso", "UV_OT_select_circle",
    "UV_OT_select_more", "UV_OT_select_less", "UV_OT_select_overlap",
    "UV_OT_select_by_winding", "UV_OT_select_similar", "UV_OT_select_tile",
    "UV_OT_custom_region_set", "UV_OT_select_mode",
];
#[cfg(test)]
mod tests {
    use super::*;
    fn loops() -> Vec<UvLoop> {
        let mk = |vert, edge, uv| UvLoop { vert, edge, face: 0, object: 0, uv,
            vert_selected: vert == 0, edge_selected: false,
            face_selected: false, face_visible: true };
        vec![mk(0, 0, [0.0, 0.0]), mk(1, 1, [1.0, 0.0]),
             mk(2, 2, [1.0, 1.0]), mk(3, 3, [0.0, 1.0])]
    }
    #[test] fn nearest() {
        let mut hit = UvNearestHit::init_max_default();
        assert!(uv_find_nearest_vert(&loops(), [0.9, 0.1], 0.0, &mut hit));
        assert_eq!(hit.loop_index, Some(1));
        let mut hit = UvNearestHit::init_max_default();
        assert!(uv_find_nearest_face_ex(&loops(), [0.5, 0.5], &mut hit, true));
        assert_eq!(hit.face, Some(0));
        let mut hit = UvNearestHit::init_max_default();
        assert!(!uv_find_nearest_face_ex(&loops(), [5.0, 5.0], &mut hit, true));
        assert!(uvedit_select_is_any_selected(&loops()));
        assert_eq!(DECLARED_OPERATORS.len(), 36);
    }
}
