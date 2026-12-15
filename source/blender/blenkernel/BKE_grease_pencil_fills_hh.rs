//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_grease_pencil_fills.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Grouping grease-pencil curves into fill shapes by the fill_id attribute.
//! Omissions: CurvesGeometry/IndexMask are local index lists; FillCache construction from real drawing data is reduced to shape grouping.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_grease_pencil_fills.hh";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeData {
    pub shape_map: Vec<i32>,
    pub shape_offsets: Vec<i32>,
}
impl ShapeData {
    pub fn shapes(&self) -> Vec<&[i32]> {
        self.shape_offsets.windows(2)
            .map(|w| &self.shape_map[w[0] as usize..w[1] as usize]).collect()
    }
    pub fn shapes_num(&self) -> usize { self.shape_offsets.len().saturating_sub(1) }
}

/// Group curves by fill_id: zero ids are single-curve shapes, equal non-zero
/// ids form one shape, ordered by first occurrence.
pub fn shapes_from_fill_ids(fill_ids: &[i32], curves_num: usize) -> ShapeData {
    let mut order: Vec<i32> = Vec::new();
    let mut groups: HashMap<i32, Vec<i32>> = HashMap::new();
    for i in 0..curves_num {
        let id = fill_ids.get(i).copied().unwrap_or(0);
        if id == 0 {
            order.push(-(i as i32) - 1);
            groups.insert(-(i as i32) - 1, vec![i as i32]);
        } else {
            if !groups.contains_key(&id) { order.push(id); }
            groups.entry(id).or_default().push(i as i32);
        }
    }
    let mut data = ShapeData { shape_map: Vec::new(), shape_offsets: vec![0] };
    for key in order {
        data.shape_map.extend_from_slice(&groups[&key]);
        data.shape_offsets.push(data.shape_map.len() as i32);
    }
    data
}

#[derive(Clone, Debug, PartialEq)]
pub struct FillCache { pub shapes: ShapeData }
pub fn fill_cache_from_fill_ids(fill_ids: &[i32]) -> Option<FillCache> {
    if fill_ids.iter().all(|&id| id == 0) { return None; }
    Some(FillCache { shapes: shapes_from_fill_ids(fill_ids, fill_ids.len()) })
}

pub fn get_next_available_fill_id(fill_ids: &[i32]) -> i32 {
    fill_ids.iter().copied().filter(|&id| id > 0).max().map(|m| m + 1).unwrap_or(1)
}
pub fn gather_next_available_fill_ids(fill_ids: &[i32], out: &mut [i32]) {
    let mut next = get_next_available_fill_id(fill_ids);
    for slot in out.iter_mut() { *slot = next; next += 1; }
}
pub fn gather_next_available_fill_ids_masked(fill_ids: &[i32], mask: &[usize], out: &mut [i32]) {
    let mut next = get_next_available_fill_id(fill_ids);
    for &i in mask {
        if let Some(slot) = out.get_mut(i) { *slot = next; next += 1; }
    }
}

/// Expand a curve selection to whole shapes.
pub fn curves_mask_to_shapes(curve_mask: &[usize], shapes: &ShapeData) -> Vec<usize> {
    let mut result: Vec<usize> = Vec::new();
    for shape in shapes.shapes() {
        if shape.iter().any(|c| curve_mask.contains(&(*c as usize))) {
            result.extend(shape.iter().map(|&c| c as usize));
        }
    }
    result.sort_unstable(); result.dedup(); result
}
/// Selected curves (any domain reduced to curve indices) expanded to fills.
pub fn selected_mask_to_fills(selected_curves: &[usize], fill_ids: &[i32]) -> Vec<usize> {
    curves_mask_to_shapes(selected_curves, &shapes_from_fill_ids(fill_ids, fill_ids.len()))
}
/// Give kept strokes fresh fill ids so separated geometry no longer shares
/// fill shapes with the original.
pub fn separate_fill_ids(fill_ids: &mut [i32], strokes_to_keep: &[usize]) {
    let mut next = get_next_available_fill_id(fill_ids);
    let mut remap: HashMap<i32, i32> = HashMap::new();
    for &i in strokes_to_keep {
        if let Some(id) = fill_ids.get_mut(i) {
            if *id != 0 {
                let new = *remap.entry(*id).or_insert_with(|| { let n = next; next += 1; n });
                *id = new;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouping_matches_header_example() {
        // 0 0 a 0 a c a b b with a=1,b=2,c=3
        let ids = [0, 0, 1, 0, 1, 3, 1, 2, 2];
        let data = shapes_from_fill_ids(&ids, ids.len());
        assert_eq!(data.shape_map, vec![0, 1, 2, 4, 6, 3, 5, 7, 8]);
        assert_eq!(data.shape_offsets, vec![0, 1, 2, 5, 6, 7, 9]);
        assert_eq!(get_next_available_fill_id(&ids), 4);
        assert_eq!(curves_mask_to_shapes(&[4], &data), vec![2, 4, 6]);
        let mut copy = ids;
        separate_fill_ids(&mut copy, &[2, 4, 6]);
        assert_eq!(copy[2], copy[4]); assert_ne!(copy[2], 1);
    }
}
