//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_rip.cc`.
//! Rip deselects the cursor side of a selected UV edge/vertex fan, leaving
//! the far side selected so a following transform tears the UVs apart.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_rip.cc";
pub const ORIGINAL_LINES: u32 = 1027;
pub const STATUS: &str = "written-partial: BMesh radial/fan loop walks and sync-select flushing replaced by stand-in loop fans";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 11;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
                         pub description: &'static str, pub flag: u32,
                         pub properties: &'static [&'static str] }
pub const OPERATOR: OperatorDef = OperatorDef {
    idname: "UV_OT_rip", name: "Rip UVs",
    description: "Rip selected vertices or a selected region",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR,
    properties: &["location"],
};
/// Per-loop rip bookkeeping (ULData bitfields upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UlData {
    pub is_select_edge: bool,
    pub is_select_vert_single: bool,
    pub is_select_all: bool,
    pub in_stack: bool,
    pub in_rip_pairs: bool,
    pub side: bool,
    pub side_was_swapped: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct UvLoop {
    pub vert: usize, pub edge: usize, pub face: usize,
    pub uv: [f32; 2], pub next_uv: [f32; 2],
    pub face_center: [f32; 2],
    pub selected: bool, pub edge_selected: bool, pub face_visible: bool,
}
fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[1] - a[1] * b[0] }
/// Angle of a loop's face direction around its vertex, for fan ordering.
pub fn bm_loop_calc_uv_angle_from_dir(loop_uv: [f32; 2], face_center: [f32; 2],
                                      dir: [f32; 2], aspect_y: f32) -> f32 {
    let mut d = sub(face_center, loop_uv);
    d[1] *= aspect_y;
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len == 0.0 { return 0.0; }
    d = [d[0] / len, d[1] / len];
    cross(dir, d).atan2(dot(dir, d))
}
#[derive(Clone, Debug, Default)]
pub struct UvRipPairs { pub loops: Vec<usize>, pub sides: Vec<bool> }
impl UvRipPairs {
    pub fn loop_count_on_side(&self, side: bool) -> usize {
        self.sides.iter().filter(|s| **s == side).count()
    }
    pub fn calc_center_and_direction(&self, loops: &[UvLoop])
        -> Option<([f32; 2], [[f32; 2]; 2])> {
        if self.loops.is_empty() { return None; }
        let mut center = [0.0f32; 2];
        let mut dirs = [[0.0f32; 2]; 2];
        let mut counts = [0usize; 2];
        for (idx, side) in self.loops.iter().zip(&self.sides) {
            let l = loops[*idx];
            center[0] += l.uv[0]; center[1] += l.uv[1];
            let d = sub(l.face_center, l.uv);
            let s = *side as usize;
            dirs[s][0] += d[0]; dirs[s][1] += d[1]; counts[s] += 1;
        }
        center[0] /= self.loops.len() as f32;
        center[1] /= self.loops.len() as f32;
        for s in 0..2 {
            if counts[s] > 0 {
                dirs[s][0] /= counts[s] as f32;
                dirs[s][1] /= counts[s] as f32;
                let len = (dirs[s][0].powi(2) + dirs[s][1].powi(2)).sqrt();
                if len > 0.0 { dirs[s] = [dirs[s][0] / len, dirs[s][1] / len]; }
            }
        }
        Some((center, dirs))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StickyMode { Disabled, SharedVertex, SharedLocation, Vertex }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RipResult { Changed, NoChange, Error(&'static str) }
/// Rip one object's loops. `cursor` is the mouse location in UV space.
pub fn uv_rip_object(loops: &mut [UvLoop], cursor: [f32; 2], aspect_y: f32,
                     sticky: StickyMode, sync_select: bool,
                     sync_ignore: bool) -> RipResult {
    if sticky == StickyMode::Vertex {
        return RipResult::Error("Rip is not compatible with vertex sticky selection");
    }
    if sync_select && sync_ignore {
        return RipResult::Error(
            "Rip is only compatible with sync-select with vertex/edge selection");
    }
    let _ = aspect_y;
    let mut changed = false;
    let mut edge_selected = false;
    let mut vert_selected = false;
    // Edge rip: selected edges with loops on both sides.
    let mut edges: Vec<usize> = Vec::new();
    for l in loops.iter() {
        if l.face_visible && l.edge_selected && !edges.contains(&l.edge) {
            edges.push(l.edge);
        }
    }
    for edge in edges {
        edge_selected = true;
        let pair_loops: Vec<usize> = loops.iter().enumerate()
            .filter(|(_, l)| l.face_visible && l.edge == edge)
            .map(|(i, _)| i).collect();
        if pair_loops.len() < 2 { continue; }
        let first = loops[pair_loops[0]];
        let edge_dir = sub(first.next_uv, first.uv);
        // Side of each loop's face relative to the edge line.
        let sides: Vec<bool> = pair_loops.iter()
            .map(|i| cross(edge_dir, sub(loops[*i].face_center, first.uv)) >= 0.0)
            .collect();
        if sides.iter().all(|s| *s == sides[0]) { continue; }
        let rip = UvRipPairs { loops: pair_loops.clone(), sides: sides.clone() };
        if let Some((center, dir_side)) = rip.calc_center_and_direction(loops) {
            let mut dir_cursor = sub(center, cursor);
            let len = (dir_cursor[0].powi(2) + dir_cursor[1].powi(2)).sqrt();
            if len > 0.0 { dir_cursor = [dir_cursor[0] / len, dir_cursor[1] / len]; }
            let side_from_cursor =
                dot(dir_side[0], dir_cursor) - dot(dir_side[1], dir_cursor) < 0.0;
            for (idx, side) in pair_loops.iter().zip(&sides) {
                if *side == side_from_cursor && loops[*idx].selected {
                    loops[*idx].selected = false;
                    loops[*idx].edge_selected = false;
                    changed = true;
                }
            }
        }
    }
    if edge_selected {
        if changed { return RipResult::Changed; }
        return RipResult::Error("Edge must have connected edges");
    }
    // Vertex rip: selected loops whose fan is not fully selected.
    let mut verts: Vec<usize> = Vec::new();
    for l in loops.iter() {
        if l.face_visible && l.selected && !verts.contains(&l.vert) {
            verts.push(l.vert);
        }
    }
    for vert in verts {
        let fan: Vec<usize> = loops.iter().enumerate()
            .filter(|(_, l)| l.face_visible && l.vert == vert
                    && (l.uv[0] - loops.iter().find(|x| x.vert == vert).unwrap().uv[0]).abs() < 1e-6
                    && (l.uv[1] - loops.iter().find(|x| x.vert == vert).unwrap().uv[1]).abs() < 1e-6)
            .map(|(i, _)| i).collect();
        let selected_in_fan: Vec<usize> =
            fan.iter().copied().filter(|i| loops[*i].selected).collect();
        if selected_in_fan.is_empty() || selected_in_fan.len() == fan.len() { continue; }
        vert_selected = true;
        let vert_uv = loops[fan[0]].uv;
        let to_cursor = sub(cursor, vert_uv);
        // Deselect selected loops on the cursor side of the fan; the rest
        // stay selected and tear away under the following transform. If
        // that would deselect everything, keep the farthest loop.
        let mut to_deselect: Vec<usize> = selected_in_fan.iter().copied()
            .filter(|i| dot(sub(loops[*i].face_center, vert_uv), to_cursor) > 0.0)
            .collect();
        if to_deselect.len() == selected_in_fan.len() && to_deselect.len() > 1 {
            to_deselect.pop();
        }
        for i in to_deselect {
            loops[i].selected = false;
            changed = true;
        }
    }
    if vert_selected && !changed {
        return RipResult::Error("Vertex must have connected vertices");
    }
    if changed { RipResult::Changed } else { RipResult::NoChange }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
pub fn uv_rip_exec(objects: &mut [Vec<UvLoop>], location: [f32; 2], aspect_y: f32,
                   sticky: StickyMode, sync_select: bool, sync_ignore: bool)
    -> (OperatorStatus, Option<&'static str>) {
    let mut changed = false;
    let mut error = None;
    for loops in objects.iter_mut() {
        match uv_rip_object(loops, location, aspect_y, sticky, sync_select, sync_ignore) {
            RipResult::Changed => changed = true,
            RipResult::Error(e) => error = Some(e),
            RipResult::NoChange => {}
        }
    }
    if changed { (OperatorStatus::Finished, None) }
    else { (OperatorStatus::Cancelled, error.or(Some("No UVs to rip"))) }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn loop_(vert: usize, edge: usize, face: usize, uv: [f32; 2],
             next_uv: [f32; 2], center: [f32; 2]) -> UvLoop {
        UvLoop { vert, edge, face, uv, next_uv, face_center: center,
                 selected: true, edge_selected: false, face_visible: true }
    }
    #[test] fn edge_rip_deselects_cursor_side() {
        // Two quads sharing vertical edge x=1; cursor on the right.
        let mut loops = vec![
            loop_(1, 5, 0, [1.0, 0.0], [1.0, 1.0], [0.5, 0.5]),
            loop_(2, 5, 1, [1.0, 1.0], [1.0, 0.0], [1.5, 0.5]),
        ];
        loops[0].edge_selected = true;
        loops[1].edge_selected = true;
        let result = uv_rip_object(&mut loops, [2.0, 0.5], 1.0,
                                   StickyMode::SharedLocation, false, false);
        assert_eq!(result, RipResult::Changed);
        assert!(loops[0].selected, "far side stays selected");
        assert!(!loops[1].selected, "cursor side deselected");
    }
    #[test] fn sticky_vertex_rejected() {
        let mut loops = vec![loop_(0, 0, 0, [0.0, 0.0], [1.0, 0.0], [0.5, 0.5])];
        assert!(matches!(
            uv_rip_object(&mut loops, [0.0, 0.0], 1.0, StickyMode::Vertex, false, false),
            RipResult::Error(_)));
        assert_eq!(OPERATOR.idname, "UV_OT_rip");
        assert!(OPERATOR.flag & OPTYPE_DEPENDS_ON_CURSOR != 0);
    }
    #[test] fn vert_rip() {
        // Fan of two faces at vert 0, only one loop selected is not a rip;
        // both selected plus an unselected third loop is.
        let mut loops = vec![
            loop_(0, 0, 0, [0.5, 0.5], [1.0, 0.0], [0.8, 0.2]),
            loop_(0, 1, 1, [0.5, 0.5], [0.0, 0.0], [0.2, 0.2]),
            loop_(0, 2, 2, [0.5, 0.5], [0.0, 1.0], [0.2, 0.8]),
        ];
        loops[2].selected = false;
        let result = uv_rip_object(&mut loops, [1.0, 0.0], 1.0,
                                   StickyMode::SharedLocation, false, false);
        assert_eq!(result, RipResult::Changed);
        assert!(!loops[0].selected);
        assert!(loops[1].selected);
    }
}
