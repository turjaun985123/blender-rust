//! Sculpt mask API declarations (paint_mask.hh): trait surface over stand-ins,
//! with the pure slice operations implemented here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_mask.hh";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

/// Forward-declared upstream types, as opaque stand-ins.
#[derive(Clone, Debug, Default)]
pub struct BMesh { pub vert_masks: Vec<f32>, pub vert_hidden: Vec<bool> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BMVert(pub usize);
#[derive(Clone, Copy, Debug, Default)]
pub struct CcgKey { pub grid_size: i32, pub level: i32 }
#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub evaluated: bool }
#[derive(Clone, Debug, Default)]
pub struct Object { pub mask: Vec<f32>, pub hide: Vec<bool> }
#[derive(Clone, Debug, Default)]
pub struct SubdivCcg { pub grids: Vec<Vec<f32>>, pub grid_hidden: Vec<Vec<bool>> }
#[derive(Clone, Copy, Debug)]
pub struct WmOperatorType { pub idname: &'static str, pub name: &'static str }
#[derive(Clone, Debug, Default)]
pub struct PbvhNode { pub verts: Vec<usize> }

pub fn duplicate_mask(object: &Object) -> Vec<f32> { object.mask.clone() }

/// masks = mix(masks, new_masks, factor)
pub fn mix_new_masks(new_masks: &[f32], factor: f32, masks: &mut [f32]) {
    for (m, n) in masks.iter_mut().zip(new_masks) {
        *m += (*n - *m) * factor;
    }
}
pub fn mix_new_masks_factors(new_masks: &[f32], factors: &[f32], masks: &mut [f32]) {
    for ((m, n), f) in masks.iter_mut().zip(new_masks).zip(factors) {
        *m += (*n - *m) * f;
    }
}
pub fn clamp_mask(masks: &mut [f32]) {
    for m in masks { *m = m.clamp(0.0, 1.0); }
}
pub fn invert_mask(masks: &mut [f32]) {
    for m in masks { *m = 1.0 - *m; }
}

pub fn gather_mask_grids(ccg: &SubdivCcg, grids: &[i32], r_mask: &mut [f32]) {
    let mut dst = 0usize;
    for &g in grids {
        if let Some(grid) = ccg.grids.get(g as usize) {
            for &v in grid {
                if dst < r_mask.len() { r_mask[dst] = v; dst += 1; }
            }
        }
    }
}
pub fn gather_mask_bmesh(bm: &BMesh, verts: &[BMVert], r_mask: &mut [f32]) {
    for (dst, v) in r_mask.iter_mut().zip(verts) {
        *dst = bm.vert_masks.get(v.0).copied().unwrap_or(0.0);
    }
}
pub fn scatter_mask_grids(mask: &[f32], ccg: &mut SubdivCcg, grids: &[i32]) {
    let mut src = 0usize;
    for &g in grids {
        if let Some(grid) = ccg.grids.get_mut(g as usize) {
            for v in grid.iter_mut() {
                if src < mask.len() { *v = mask[src]; src += 1; }
            }
        }
    }
}
pub fn scatter_mask_bmesh(mask: &[f32], bm: &mut BMesh, verts: &[BMVert]) {
    for (src, v) in mask.iter().zip(verts) {
        if let Some(m) = bm.vert_masks.get_mut(v.0) { *m = *src; }
    }
}

/// Average of each vert's neighbours (adjacency supplied by caller).
pub fn average_neighbor_mask_bmesh(neighbors: &[Vec<usize>], vert_masks: &[f32],
                                   new_masks: &mut [f32]) {
    for (i, out) in new_masks.iter_mut().enumerate() {
        let ns = neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        *out = if ns.is_empty() {
            vert_masks.get(i).copied().unwrap_or(0.0)
        } else {
            ns.iter().filter_map(|&n| vert_masks.get(n)).sum::<f32>() / ns.len() as f32
        };
    }
}

/// Write mask for each node, storing undo data (previous values returned).
pub fn write_mask_mesh(object: &mut Object, node_mask: &[usize],
                       mut write_fn: impl FnMut(&mut [f32], &[usize])) -> Vec<f32> {
    let undo = object.mask.clone();
    write_fn(&mut object.mask, node_mask);
    undo
}

/// Like write_mask_mesh but only for visible verts; returns whether changed.
pub fn update_mask_mesh(object: &mut Object, node_mask: &[usize],
                        mut update_fn: impl FnMut(&mut [f32], &[usize])) -> bool {
    let before = object.mask.clone();
    let visible: Vec<usize> = node_mask.iter().copied()
        .filter(|&i| !object.hide.get(i).copied().unwrap_or(false)).collect();
    update_fn(&mut object.mask, &visible);
    object.mask != before
}

pub fn mask_equals_array_grids(masks: &[f32], _key: &CcgKey, _grids: &[i32],
                               values: &[f32]) -> bool {
    masks.len() == values.len()
        && masks.iter().zip(values).all(|(a, b)| a == b)
}
pub fn mask_equals_array_bmesh(bm: &BMesh, verts: &[BMVert], values: &[f32]) -> bool {
    verts.len() == values.len()
        && verts.iter().zip(values)
            .all(|(v, val)| bm.vert_masks.get(v.0).copied().unwrap_or(0.0) == *val)
}

pub fn paint_ot_mask_flood_fill() -> WmOperatorType {
    WmOperatorType { idname: "PAINT_OT_mask_flood_fill", name: "Mask Flood Fill" }
}
pub fn paint_ot_mask_lasso_gesture() -> WmOperatorType {
    WmOperatorType { idname: "PAINT_OT_mask_lasso_gesture", name: "Mask Lasso Gesture" }
}
pub fn paint_ot_mask_box_gesture() -> WmOperatorType {
    WmOperatorType { idname: "PAINT_OT_mask_box_gesture", name: "Mask Box Gesture" }
}
pub fn paint_ot_mask_line_gesture() -> WmOperatorType {
    WmOperatorType { idname: "PAINT_OT_mask_line_gesture", name: "Mask Line Gesture" }
}
pub fn paint_ot_mask_polyline_gesture() -> WmOperatorType {
    WmOperatorType { idname: "PAINT_OT_mask_polyline_gesture", name: "Mask Polyline Gesture" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slice_ops() {
        let mut m = vec![0.0, 1.0, 2.0];
        mix_new_masks(&[1.0, 1.0, 1.0], 0.5, &mut m);
        assert_eq!(m, vec![0.5, 1.0, 1.5]);
        clamp_mask(&mut m);
        invert_mask(&mut m);
        assert_eq!(m, vec![0.5, 0.0, 0.0]);
    }
    #[test]
    fn gather_scatter_roundtrip() {
        let mut ccg = SubdivCcg { grids: vec![vec![0.1, 0.2], vec![0.3]], grid_hidden: vec![] };
        let mut buf = [0.0; 3];
        gather_mask_grids(&ccg, &[0, 1], &mut buf);
        assert_eq!(buf, [0.1, 0.2, 0.3]);
        scatter_mask_grids(&[0.9, 0.8, 0.7], &mut ccg, &[0, 1]);
        assert_eq!(ccg.grids[1], vec![0.7]);
    }
}
