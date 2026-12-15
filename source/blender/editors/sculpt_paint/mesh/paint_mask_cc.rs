//! Sculpt mask operations: mix/clamp/invert, gather/scatter for mesh, grids
//! and BMesh, flood-fill and gesture mask operators, over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_mask.cc";
pub const ORIGINAL_LINES: u32 = 1090;
pub const STATUS: &str = "written-partial: real PBVH/depsgraph/undo/gesture system and attribute storage are stand-ins; mesh/grids/BMesh mask logic implemented over arrays";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhType { Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Debug, Default)]
pub struct MaskObject {
    pub pbvh_type: PbvhType,
    /// Mesh: per-vert mask. Grids: flattened grids. BMesh: per-vert mask.
    pub mask: Vec<f32>,
    pub hide: Vec<bool>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub has_mask_attribute: bool,
}
impl Default for PbvhType { fn default() -> Self { PbvhType::Mesh } }

pub fn duplicate_mask(object: &MaskObject) -> Vec<f32> { object.mask.clone() }
pub fn mix_new_masks(new_masks: &[f32], factor: f32, masks: &mut [f32]) {
    for (m, n) in masks.iter_mut().zip(new_masks) { *m += (*n - *m) * factor; }
}
pub fn mix_new_masks_factors(new_masks: &[f32], factors: &[f32], masks: &mut [f32]) {
    for ((m, n), f) in masks.iter_mut().zip(new_masks).zip(factors) {
        *m += (*n - *m) * f;
    }
}
pub fn clamp_mask(masks: &mut [f32]) { for m in masks { *m = m.clamp(0.0, 1.0); } }
pub fn invert_mask_slice(masks: &mut [f32]) { for m in masks { *m = 1.0 - *m; } }

// Grids are stored as Vec of grids in the header stand-in; here flattened
// with explicit grid ranges (start, len).
pub fn gather_mask_grids(grids_data: &[Vec<f32>], grids: &[i32], r_mask: &mut [f32]) {
    let mut dst = 0;
    for &g in grids {
        if let Some(grid) = grids_data.get(g as usize) {
            for &v in grid { if dst < r_mask.len() { r_mask[dst] = v; dst += 1; } }
        }
    }
}
pub fn scatter_mask_grids(mask: &[f32], grids_data: &mut [Vec<f32>], grids: &[i32]) {
    let mut src = 0;
    for &g in grids {
        if let Some(grid) = grids_data.get_mut(g as usize) {
            for v in grid.iter_mut() { if src < mask.len() { *v = mask[src]; src += 1; } }
        }
    }
}
pub fn gather_mask_bmesh(vert_masks: &[f32], verts: &[usize], r_mask: &mut [f32]) {
    for (d, &v) in r_mask.iter_mut().zip(verts) {
        *d = vert_masks.get(v).copied().unwrap_or(0.0);
    }
}
pub fn scatter_mask_bmesh(mask: &[f32], vert_masks: &mut [f32], verts: &[usize]) {
    for (&s, &v) in mask.iter().zip(verts) {
        if let Some(m) = vert_masks.get_mut(v) { *m = s; }
    }
}

fn average_masks(vert_masks: &[f32], verts: &[usize]) -> f32 {
    if verts.is_empty() { return 0.0; }
    verts.iter().filter_map(|&v| vert_masks.get(v)).sum::<f32>() / verts.len() as f32
}
pub fn average_neighbor_mask_bmesh(neighbors: &[Vec<usize>], vert_masks: &[f32],
                                   new_masks: &mut [f32]) {
    for (i, out) in new_masks.iter_mut().enumerate() {
        let ns = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        *out = if ns.is_empty() {
            vert_masks.get(i).copied().unwrap_or(0.0)
        } else { average_masks(vert_masks, ns) };
    }
}

pub fn get_hidden_verts(node_verts: &[usize], hide_vert: &[bool]) -> Vec<usize> {
    if hide_vert.is_empty() { return Vec::new(); }
    node_verts.iter().copied()
        .filter(|&v| hide_vert.get(v).copied().unwrap_or(false)).collect()
}

/// write_mask_mesh: apply to node verts, return undo snapshot.
pub fn write_mask_mesh(object: &mut MaskObject, verts: &[usize],
                       mut write_fn: impl FnMut(&mut [f32], &[usize])) -> Vec<f32> {
    let undo = object.mask.clone();
    object.has_mask_attribute = true;
    write_fn(&mut object.mask, verts);
    undo
}
/// update_mask_mesh: visible verts only; true iff data changed (redraw tag).
pub fn update_mask_mesh(object: &mut MaskObject, verts: &[usize],
                        mut update_fn: impl FnMut(&mut [f32], &[usize])) -> bool {
    let before = object.mask.clone();
    let visible: Vec<usize> = verts.iter().copied()
        .filter(|&v| !object.hide.get(v).copied().unwrap_or(false)).collect();
    update_fn(&mut object.mask, &visible);
    object.mask != before
}

pub fn mask_equals_array_grids(masks: &[f32], values: &[f32]) -> bool {
    masks.len() == values.len() && masks.iter().zip(values).all(|(a, b)| a == b)
}
pub fn mask_equals_array_bmesh(vert_masks: &[f32], verts: &[usize], values: &[f32]) -> bool {
    verts.len() == values.len() && verts.iter().zip(values)
        .all(|(&v, val)| vert_masks.get(v).copied().unwrap_or(0.0) == *val)
}

/// try_remove_mask_mesh: remove attribute when mask is uniformly zero
/// (nothing masked) — returns true if removed.
pub fn try_remove_mask_mesh(object: &mut MaskObject) -> bool {
    if object.has_mask_attribute && object.mask.iter().all(|&m| m == 0.0) {
        object.has_mask_attribute = false;
        object.mask.iter_mut().for_each(|m| *m = 0.0);
        true
    } else { false }
}

// ---- Flood fill ------------------------------------------------------------
/// Mapped to eSelectOp upstream (Value=SEL_OP_SUB, InverseValue=SEL_OP_ADD,
/// InverseMeshValue=SEL_OP_XOR) for gesture keymap compatibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloodFillMode { Value, InverseValue, InverseMeshValue }
pub const MODE_ITEMS: &[(&str, &str)] = &[
    ("VALUE", "Value"),
    ("VALUE_INVERSE", "Value Inverted"),
    ("INVERT", "Invert"),
];

fn fill_mask_mesh(object: &mut MaskObject, value: f32) {
    object.has_mask_attribute = true;
    for (i, m) in object.mask.iter_mut().enumerate() {
        if !object.hide.get(i).copied().unwrap_or(false) { *m = value; }
    }
}
fn fill_mask_grids(grids_data: &mut [Vec<f32>], hidden: &[Vec<bool>], value: f32) {
    for (gi, grid) in grids_data.iter_mut().enumerate() {
        for (i, m) in grid.iter_mut().enumerate() {
            let hid = hidden.get(gi).and_then(|h| h.get(i)).copied().unwrap_or(false);
            if !hid { *m = value; }
        }
    }
}
fn fill_mask_bmesh(vert_masks: &mut [f32], hidden: &[bool], value: f32) {
    for (i, m) in vert_masks.iter_mut().enumerate() {
        if !hidden.get(i).copied().unwrap_or(false) { *m = value; }
    }
}
pub fn fill_mask(object: &mut MaskObject, value: f32) {
    match object.pbvh_type {
        PbvhType::Mesh => fill_mask_mesh(object, value),
        // Flattened stand-in shares the same visible-only fill.
        PbvhType::Grids | PbvhType::BMesh => fill_mask_bmesh(&mut object.mask, &object.hide, value),
    }
}
fn invert_mask_grids(grids_data: &mut [Vec<f32>], hidden: &[Vec<bool>]) {
    for (gi, grid) in grids_data.iter_mut().enumerate() {
        for (i, m) in grid.iter_mut().enumerate() {
            let hid = hidden.get(gi).and_then(|h| h.get(i)).copied().unwrap_or(false);
            if !hid { *m = 1.0 - *m; }
        }
    }
}
fn invert_mask_bmesh(vert_masks: &mut [f32], hidden: &[bool]) {
    for (i, m) in vert_masks.iter_mut().enumerate() {
        if !hidden.get(i).copied().unwrap_or(false) { *m = 1.0 - *m; }
    }
}
pub fn invert_mask(object: &mut MaskObject) {
    // Visible only, all PBVH types.
    invert_mask_bmesh(&mut object.mask, &object.hide);
}

pub fn mask_flood_fill_exec(object: &mut MaskObject, mode: FloodFillMode,
                            value: f32) -> OperatorStatus {
    let value = value.clamp(0.0, 1.0); // RNA range 0..1
    match mode {
        FloodFillMode::Value => fill_mask(object, value),
        FloodFillMode::InverseValue => fill_mask(object, 1.0 - value),
        FloodFillMode::InverseMeshValue => invert_mask(object),
    }
    OperatorStatus::Finished
}

// ---- Gestures --------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GestureShape { Lasso, Box, Line, Polyline }
#[derive(Clone, Copy, Debug)]
pub struct MaskOperation { pub mode: FloodFillMode, pub value: f32 }

pub fn mask_gesture_get_new_value(elem: f32, mode: FloodFillMode, value: f32) -> f32 {
    match mode {
        FloodFillMode::Value => value,
        FloodFillMode::InverseValue => 1.0 - value,
        FloodFillMode::InverseMeshValue => 1.0 - elem,
    }
}

/// gesture_apply_for_symmetry_pass (one pass): affected & not clipped &
/// visible elements get the new value. `affected` is gesture::is_affected
/// over position/normal; `clipped` is view clipping test.
pub fn gesture_apply_for_symmetry_pass(
    object: &mut MaskObject,
    verts: &[usize],
    op: &MaskOperation,
    affected: impl Fn([f32; 3], [f32; 3]) -> bool,
    clipped: impl Fn([f32; 3]) -> bool,
) -> bool {
    let positions = object.positions.clone();
    let normals = object.normals.clone();
    update_mask_mesh(object, verts, |mask, visible| {
        for &vert in visible {
            let pos = positions.get(vert).copied().unwrap_or([0.0; 3]);
            let nor = normals.get(vert).copied().unwrap_or([0.0, 0.0, 1.0]);
            if clipped(pos) { continue; }
            if affected(pos, nor) {
                if let Some(m) = mask.get_mut(vert) {
                    *m = mask_gesture_get_new_value(*m, op.mode, op.value);
                }
            }
        }
    })
}

/// Symmetry passes: mirror affected test across enabled axes (X/Y/Z flags).
pub fn gesture_apply(object: &mut MaskObject, verts: &[usize], op: &MaskOperation,
                     symmetry_axes: [bool; 3],
                     affected: impl Fn([f32; 3], [f32; 3]) -> bool + Copy,
                     clipped: impl Fn([f32; 3]) -> bool + Copy) -> bool {
    let mut changed = gesture_apply_for_symmetry_pass(object, verts, op, affected, clipped);
    for axis in 0..3 {
        if symmetry_axes[axis] {
            let mirror = move |mut p: [f32; 3], mut n: [f32; 3]| {
                p[axis] = -p[axis]; n[axis] = -n[axis];
                affected(p, n)
            };
            changed |= gesture_apply_for_symmetry_pass(object, verts, op, mirror, clipped);
        }
    }
    changed
}

pub fn gesture_exec(object: &mut MaskObject, verts: &[usize], op: &MaskOperation,
                    sculpt_poll_ok: bool,
                    affected: impl Fn([f32; 3], [f32; 3]) -> bool + Copy)
    -> OperatorStatus {
    if !sculpt_poll_ok { return OperatorStatus::Cancelled; }
    gesture_apply(object, verts, op, [false; 3], affected, |_| false);
    OperatorStatus::Finished
}
pub fn gesture_box_exec(o: &mut MaskObject, v: &[usize], op: &MaskOperation,
                        rect: ([f32; 2], [f32; 2])) -> OperatorStatus {
    gesture_exec(o, v, op, true, move |p, _| {
        p[0] >= rect.0[0] && p[0] <= rect.1[0] && p[1] >= rect.0[1] && p[1] <= rect.1[1]
    })
}
pub fn gesture_lasso_exec(o: &mut MaskObject, v: &[usize], op: &MaskOperation,
                          polygon: &[[f32; 2]]) -> OperatorStatus {
    let poly = polygon.to_vec();
    gesture_exec(o, v, op, true, move |p, _| point_in_polygon([p[0], p[1]], &poly))
}
pub fn gesture_polyline_exec(o: &mut MaskObject, v: &[usize], op: &MaskOperation,
                             polygon: &[[f32; 2]]) -> OperatorStatus {
    gesture_lasso_exec(o, v, op, polygon) // polyline uses Lasso shape upstream
}
pub fn gesture_line_exec(o: &mut MaskObject, v: &[usize], op: &MaskOperation,
                         a: [f32; 2], b: [f32; 2]) -> OperatorStatus {
    // Active side of the line: cross product sign >= 0.
    gesture_exec(o, v, op, true, move |p, _| {
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) >= 0.0
    })
}
pub fn point_in_polygon(pt: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    if n < 3 { return false; }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (polygon[i][0], polygon[i][1]);
        let (xj, yj) = (polygon[j][0], polygon[j][1]);
        if (yi > pt[1]) != (yj > pt[1])
            && pt[0] < (xj - xi) * (pt[1] - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str,
    pub depends_on_cursor: bool,
}
pub fn paint_ot_mask_flood_fill() -> OperatorType {
    OperatorType { idname: "PAINT_OT_mask_flood_fill", name: "Mask Flood Fill",
        description: "Fill the whole mask with a given value, or invert its values",
        poll: "sculpt_mode_poll", depends_on_cursor: false }
}
pub fn paint_ot_mask_lasso_gesture() -> OperatorType {
    OperatorType { idname: "PAINT_OT_mask_lasso_gesture", name: "Mask Lasso Gesture",
        description: "Mask within a shape defined by the cursor",
        poll: "sculpt_mode_poll_view3d", depends_on_cursor: true }
}
pub fn paint_ot_mask_box_gesture() -> OperatorType {
    OperatorType { idname: "PAINT_OT_mask_box_gesture", name: "Mask Box Gesture",
        description: "Mask within a rectangle defined by the cursor",
        poll: "sculpt_mode_poll_view3d", depends_on_cursor: false }
}
pub fn paint_ot_mask_line_gesture() -> OperatorType {
    OperatorType { idname: "PAINT_OT_mask_line_gesture", name: "Mask Line Gesture",
        description: "Mask to one side of a line defined by the cursor",
        poll: "sculpt_mode_poll_view3d", depends_on_cursor: false }
}
pub fn paint_ot_mask_polyline_gesture() -> OperatorType {
    OperatorType { idname: "PAINT_OT_mask_polyline_gesture", name: "Mask Polyline Gesture",
        description: "Mask within a shape defined by the cursor",
        poll: "sculpt_mode_poll_view3d", depends_on_cursor: true }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obj() -> MaskObject {
        MaskObject { mask: vec![0.0, 0.5, 1.0], hide: vec![false, true, false],
                     positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
                     normals: vec![[0.0, 0.0, 1.0]; 3], ..Default::default() }
    }
    #[test]
    fn flood_fill_visible_only() {
        let mut o = obj();
        mask_flood_fill_exec(&mut o, FloodFillMode::Value, 0.25);
        assert_eq!(o.mask, vec![0.25, 0.5, 0.25]);
        mask_flood_fill_exec(&mut o, FloodFillMode::InverseMeshValue, 0.0);
        assert_eq!(o.mask, vec![0.75, 0.5, 0.75]);
        mask_flood_fill_exec(&mut o, FloodFillMode::InverseValue, 0.25);
        assert_eq!(o.mask[0], 0.75);
    }
    #[test]
    fn gesture_box_and_new_value() {
        assert_eq!(mask_gesture_get_new_value(0.3, FloodFillMode::InverseMeshValue, 0.0), 0.7);
        let mut o = obj();
        let op = MaskOperation { mode: FloodFillMode::Value, value: 1.0 };
        gesture_box_exec(&mut o, &[0, 1, 2], &op, ([-0.5, -0.5], [0.5, 0.5]));
        assert_eq!(o.mask, vec![1.0, 0.5, 1.0]);
    }
    #[test]
    fn grids_and_average() {
        let mut grids = vec![vec![0.0, 0.0]];
        fill_mask_grids(&mut grids, &[vec![false, true]], 1.0);
        assert_eq!(grids[0], vec![1.0, 0.0]);
        invert_mask_grids(&mut grids, &[vec![false, true]]);
        assert_eq!(grids[0], vec![0.0, 0.0]);
        let mut new = [0.0; 2];
        average_neighbor_mask_bmesh(&[vec![1], vec![0]], &[0.0, 1.0], &mut new);
        assert_eq!(new, [1.0, 0.0]);
    }
}
