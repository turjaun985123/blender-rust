//! CURVES_OT_select_linked_pick: select the whole curve under the
//! cursor across all edit-mode curves objects.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/select_linked_pick.cc";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionDomain { Point, Curve }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelOp { Add, Sub }
#[derive(Clone, Debug, PartialEq)]
pub struct CurvesBlock {
    pub curves_id: usize,
    pub offsets: Vec<i32>,
    /// Screen-space positions per point (projection done by caller,
    /// standing in for ED_view3d_ob_project_mat_get + deformation).
    pub screen_positions: Vec<[f32; 2]>,
    pub cyclic: Vec<bool>,
    pub domain: SelectionDomain,
    pub point_selection: Vec<bool>,
    pub curve_selection: Vec<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosestCurveDataBlock {
    pub block_index: Option<usize>,
    pub curve_index: usize,
    pub distance_sq: f32,
}
fn segment_distance_sq(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if len_sq > 0.0 {
        (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / len_sq).clamp(0.0, 1.0)
    } else { 0.0 };
    let d = [p[0] - (a[0] + t * ab[0]), p[1] - (a[1] + t * ab[1])];
    d[0] * d[0] + d[1] * d[1]
}
/// find_closest_curve: nearest curve (by segment distance) over all
/// blocks; the original parallel-reduces with the same comparison.
pub fn find_closest_curve(blocks: &[CurvesBlock], mval: [f32; 2]) -> ClosestCurveDataBlock {
    let mut best = ClosestCurveDataBlock { block_index: None, curve_index: 0,
                                           distance_sq: f32::INFINITY };
    for (bi, block) in blocks.iter().enumerate() {
        for curve in 0..block.cyclic.len() {
            let (start, end) = (block.offsets[curve] as usize, block.offsets[curve + 1] as usize);
            if end <= start { continue; }
            let seg_count = if block.cyclic[curve] { end - start } else { end - start - 1 };
            for s in 0..seg_count.max(1) {
                let a = block.screen_positions[start + s % (end - start)];
                let b = block.screen_positions[start + (s + 1) % (end - start)];
                let d = segment_distance_sq(mval, a, b);
                if d < best.distance_sq {
                    best = ClosestCurveDataBlock { block_index: Some(bi),
                                                   curve_index: curve, distance_sq: d };
                }
            }
        }
    }
    best
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action { TagGeometry(usize), NotifyGeomData(usize) }
/// select_linked_pick: apply the selection op to the picked curve —
/// all its points in point domain, the curve flag in curve domain.
pub fn select_linked_pick(
    blocks: &mut [CurvesBlock], mval: [f32; 2], sel_op: SelOp,
) -> Option<Vec<Action>> {
    let closest = find_closest_curve(blocks, mval);
    let block = &mut blocks[closest.block_index?];
    let value = sel_op == SelOp::Add;
    match block.domain {
        SelectionDomain::Point => {
            let (start, end) = (block.offsets[closest.curve_index] as usize,
                                block.offsets[closest.curve_index + 1] as usize);
            for p in start..end {
                if let Some(sel) = block.point_selection.get_mut(p) { *sel = value; }
            }
        }
        SelectionDomain::Curve => {
            if let Some(sel) = block.curve_selection.get_mut(closest.curve_index) {
                *sel = value;
            }
        }
    }
    Some(vec![Action::TagGeometry(block.curves_id), Action::NotifyGeomData(block.curves_id)])
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flag: u32,
}
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub fn curves_ot_select_linked_pick() -> OperatorType {
    OperatorType {
        name: "Select Linked", idname: "CURVES_OT_select_linked_pick",
        description: "Select all points in the curve under the cursor",
        poll: "editable_curves_poll", flag: OPTYPE_REGISTER | OPTYPE_UNDO,
    }
}
pub const DESELECT_PROPERTY: (&str, &str, &str) = (
    "deselect", "Deselect",
    "Deselect linked control points rather than selecting them",
);
pub fn invoke_params(deselect: bool) -> SelOp {
    if deselect { SelOp::Sub } else { SelOp::Add }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn block(domain: SelectionDomain) -> CurvesBlock {
        CurvesBlock { curves_id: 1, offsets: vec![0, 2, 4],
            screen_positions: vec![[0.0, 0.0], [10.0, 0.0], [0.0, 100.0], [10.0, 100.0]],
            cyclic: vec![false, false], domain,
            point_selection: vec![false; 4], curve_selection: vec![false; 2] }
    }
    #[test]
    fn picks_nearest_curve_points() {
        let mut blocks = vec![block(SelectionDomain::Point)];
        assert!(select_linked_pick(&mut blocks, [5.0, 98.0], SelOp::Add).is_some());
        assert_eq!(blocks[0].point_selection, vec![false, false, true, true]);
    }
    #[test]
    fn curve_domain_sets_flag() {
        let mut blocks = vec![block(SelectionDomain::Curve)];
        select_linked_pick(&mut blocks, [5.0, 2.0], invoke_params(false));
        assert_eq!(blocks[0].curve_selection, vec![true, false]);
    }
}
