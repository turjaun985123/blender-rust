//! Grease-pencil fill grouping: curves sharing a non-zero `fill_id`
//! form one filled shape; id 0 means "no fill".
//!
//! Self-contained conversion. Index masks are sorted `Vec<i32>` here,
//! point/curve conversion uses explicit point offsets per curve.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/grease_pencil_fills.cc";
pub const ORIGINAL_LINES: usize = 341;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FillCache {
    /// Curve indices grouped by fill, in first-seen fill order.
    pub fill_map: Vec<i32>,
    /// Start offset of each fill in `fill_map`, plus a final total.
    pub fill_offsets: Vec<i32>,
}
impl FillCache {
    pub fn fills_num(&self) -> usize {
        self.fill_offsets.len().saturating_sub(1)
    }
    pub fn fill_curves(&self, fill: usize) -> &[i32] {
        let (a, b) = (self.fill_offsets[fill] as usize, self.fill_offsets[fill + 1] as usize);
        &self.fill_map[a..b]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeData {
    pub shape_map: Vec<i32>,
    pub shape_offsets: Vec<i32>,
}
impl ShapeData {
    pub fn shapes_num(&self) -> usize {
        self.shape_offsets.len().saturating_sub(1)
    }
    pub fn shape_curves(&self, shape: usize) -> &[i32] {
        let (a, b) = (self.shape_offsets[shape] as usize, self.shape_offsets[shape + 1] as usize);
        &self.shape_map[a..b]
    }
}

fn counts_to_offsets(counts: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(counts.len() + 1);
    let mut acc = 0i32;
    out.push(0);
    for &c in counts {
        acc += c;
        out.push(acc);
    }
    out
}

/// Group curves by non-zero fill id. `None` when the attribute is
/// absent/empty or every curve is unfilled.
pub fn fill_cache_from_fill_ids(fill_ids: Option<&[i32]>) -> Option<FillCache> {
    let fill_ids = fill_ids?;
    if fill_ids.is_empty() {
        return None;
    }
    let mut order: Vec<i32> = Vec::new();
    let mut by_fill: HashMap<i32, Vec<i32>> = HashMap::new();
    for (curve, &fill_id) in fill_ids.iter().enumerate() {
        if fill_id == 0 {
            continue;
        }
        if !by_fill.contains_key(&fill_id) {
            order.push(fill_id);
        }
        by_fill.entry(fill_id).or_default().push(curve as i32);
    }
    if order.is_empty() {
        return None;
    }
    let counts: Vec<i32> = order.iter().map(|id| by_fill[id].len() as i32).collect();
    let fill_offsets = counts_to_offsets(&counts);
    let mut fill_map = Vec::with_capacity(*fill_offsets.last().unwrap() as usize);
    for id in &order {
        fill_map.extend_from_slice(&by_fill[id]);
    }
    Some(FillCache { fill_map, fill_offsets })
}

/// Every curve belongs to exactly one shape: unfilled curves are
/// singleton shapes, curves sharing a fill id share a shape. Shapes
/// appear in order of their first curve.
pub fn shapes_from_fill_ids(fill_ids: Option<&[i32]>, num_curves: usize) -> ShapeData {
    let Some(fill_ids) = fill_ids.filter(|f| !f.is_empty()) else {
        return ShapeData {
            shape_map: (0..num_curves as i32).collect(),
            shape_offsets: (0..=num_curves as i32).collect(),
        };
    };
    debug_assert_eq!(fill_ids.len(), num_curves);
    // Shape key: Some(fill_id) for fills, None per unfilled curve.
    let mut keys: Vec<Option<i32>> = Vec::new();
    let mut members: Vec<Vec<i32>> = Vec::new();
    let mut shape_of_fill: HashMap<i32, usize> = HashMap::new();
    for (curve, &fill_id) in fill_ids.iter().enumerate() {
        if fill_id == 0 {
            keys.push(None);
            members.push(vec![curve as i32]);
        } else if let Some(&shape) = shape_of_fill.get(&fill_id) {
            members[shape].push(curve as i32);
        } else {
            shape_of_fill.insert(fill_id, keys.len());
            keys.push(Some(fill_id));
            members.push(vec![curve as i32]);
        }
    }
    let counts: Vec<i32> = members.iter().map(|m| m.len() as i32).collect();
    let shape_offsets = counts_to_offsets(&counts);
    let shape_map = members.into_iter().flatten().collect();
    ShapeData { shape_map, shape_offsets }
}

fn next_from_max(max_fill_id: i32) -> i32 {
    if max_fill_id <= 0 { 1 } else { max_fill_id + 1 }
}

pub fn get_next_available_fill_id(fill_ids: &[i32]) -> i32 {
    fill_ids.iter().max().map_or(1, |&m| next_from_max(m))
}

/// Fill `out` with consecutive fresh ids starting after the current max.
pub fn gather_next_available_fill_ids(fill_ids: &[i32], out: &mut [i32]) {
    let next = get_next_available_fill_id(fill_ids);
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = next + i as i32;
    }
}

/// Fresh ids only at masked curve positions, consecutive in mask order.
pub fn gather_next_available_fill_ids_masked(fill_ids: &[i32], curve_mask: &[i32], out: &mut [i32]) {
    let next = get_next_available_fill_id(fill_ids);
    for (pos, &curve) in curve_mask.iter().enumerate() {
        if let Some(slot) = out.get_mut(curve as usize) {
            *slot = next + pos as i32;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Curve,
}

fn point_to_curve_selection(points_by_curve: &[i32], points: &[i32]) -> Vec<i32> {
    let mut curves: Vec<i32> = Vec::new();
    for &point in points {
        // Curve whose [offset, next) range contains the point.
        let curve = match points_by_curve.binary_search(&point) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        if curve + 1 < points_by_curve.len() && curves.last() != Some(&(curve as i32)) {
            curves.push(curve as i32);
        }
    }
    curves.sort_unstable();
    curves.dedup();
    curves
}

fn curve_to_point_selection(points_by_curve: &[i32], curves: &[i32]) -> Vec<i32> {
    let mut points = Vec::new();
    for &curve in curves {
        let (a, b) = (points_by_curve[curve as usize], points_by_curve[curve as usize + 1]);
        points.extend(a..b);
    }
    points
}

/// Expand a selection so that selecting any curve (or point) of a fill
/// selects the whole fill. Unfilled curves keep their own selection.
/// `points_by_curve` has `curves_num + 1` entries.
pub fn selected_mask_to_fills(
    selected_mask: &[i32],
    fill_ids: Option<&[i32]>,
    points_by_curve: &[i32],
    domain: AttrDomain,
) -> Vec<i32> {
    let curves_num = points_by_curve.len().saturating_sub(1);
    let Some(fill_ids) = fill_ids.filter(|f| !f.is_empty()) else {
        return match domain {
            AttrDomain::Curve => selected_mask.to_vec(),
            AttrDomain::Point => {
                let curves = point_to_curve_selection(points_by_curve, selected_mask);
                curve_to_point_selection(points_by_curve, &curves)
            }
        };
    };
    let selected_curves: Vec<i32> = match domain {
        AttrDomain::Curve => selected_mask.to_vec(),
        AttrDomain::Point => point_to_curve_selection(points_by_curve, selected_mask),
    };
    let selected_set: HashSet<i32> = selected_curves.iter().copied().collect();
    let selected_fills: HashSet<i32> = selected_curves
        .iter()
        .filter_map(|&c| fill_ids.get(c as usize).copied())
        .filter(|&id| id != 0)
        .collect();
    let expanded: Vec<i32> = (0..curves_num as i32)
        .filter(|&c| {
            let id = fill_ids[c as usize];
            if id == 0 { selected_set.contains(&c) } else { selected_fills.contains(&id) }
        })
        .collect();
    match domain {
        AttrDomain::Curve => expanded,
        AttrDomain::Point => curve_to_point_selection(points_by_curve, &expanded),
    }
}

/// Map selected curves to the shapes containing them.
pub fn curves_mask_to_shapes(curve_mask: &[i32], shapes: &ShapeData) -> Vec<i32> {
    if shapes.shapes_num() == shapes.shape_map.len() {
        return curve_mask.to_vec();
    }
    let mut curve_to_shape = vec![0i32; shapes.shape_map.len()];
    for shape in 0..shapes.shapes_num() {
        for &curve in shapes.shape_curves(shape) {
            curve_to_shape[curve as usize] = shape as i32;
        }
    }
    let mut selected: Vec<i32> =
        curve_mask.iter().map(|&c| curve_to_shape[c as usize]).collect();
    selected.sort_unstable();
    selected.dedup();
    selected
}

/// Give curves outside `strokes_to_keep` fresh fill ids so a fill split
/// by separating strokes does not stay joined across the split. Ids are
/// remapped above the maximum id among kept strokes; unfilled curves
/// and the no-op cases (either side empty, kept side all unfilled)
/// are left alone.
pub fn separate_fill_ids(fill_ids: &mut [i32], strokes_to_keep: &[i32]) {
    let keep: HashSet<i32> = strokes_to_keep.iter().copied().collect();
    let to_change: Vec<i32> =
        (0..fill_ids.len() as i32).filter(|c| !keep.contains(c)).collect();
    if to_change.is_empty() || keep.is_empty() {
        return;
    }
    let max_id = strokes_to_keep.iter().map(|&c| fill_ids[c as usize]).max().unwrap_or(0);
    if max_id == 0 {
        return;
    }
    // Distinct changed ids in first-seen order get max_id+1, +2, ...
    let mut remap: HashMap<i32, i32> = HashMap::new();
    for &curve in &to_change {
        let id = fill_ids[curve as usize];
        if id != 0 && !remap.contains_key(&id) {
            let new_id = max_id + 1 + remap.len() as i32;
            remap.insert(id, new_id);
        }
    }
    for &curve in &to_change {
        let slot = &mut fill_ids[curve as usize];
        if *slot != 0 {
            *slot = remap[slot];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_cache_groups_and_skips_unfilled() {
        assert!(fill_cache_from_fill_ids(None).is_none());
        assert!(fill_cache_from_fill_ids(Some(&[])).is_none());
        assert!(fill_cache_from_fill_ids(Some(&[0, 0, 0])).is_none());
        let cache = fill_cache_from_fill_ids(Some(&[0, 0, 1, 0, 1, 4, 1, 3, 3])).unwrap();
        assert_eq!(cache.fill_map, vec![2, 4, 6, 5, 7, 8]);
        assert_eq!(cache.fill_offsets, vec![0, 3, 4, 6]);
        assert_eq!(cache.fill_curves(0), &[2, 4, 6]);
    }

    #[test]
    fn shapes_singletons_for_unfilled() {
        let shapes = shapes_from_fill_ids(Some(&[0, 2, 0, 2]), 4);
        assert_eq!(shapes.shape_map, vec![0, 1, 3, 2]);
        assert_eq!(shapes.shape_offsets, vec![0, 1, 3, 4]);
        let plain = shapes_from_fill_ids(None, 3);
        assert_eq!(plain.shape_map, vec![0, 1, 2]);
        assert_eq!(plain.shape_offsets, vec![0, 1, 2, 3]);
    }

    #[test]
    fn next_ids() {
        assert_eq!(get_next_available_fill_id(&[]), 1);
        assert_eq!(get_next_available_fill_id(&[0, -3]), 1);
        assert_eq!(get_next_available_fill_id(&[2, 7, 1]), 8);
        let mut out = [0; 3];
        gather_next_available_fill_ids(&[4], &mut out);
        assert_eq!(out, [5, 6, 7]);
        let mut masked = [0; 5];
        gather_next_available_fill_ids_masked(&[4], &[1, 4], &mut masked);
        assert_eq!(masked, [0, 5, 0, 0, 6]);
    }

    #[test]
    fn selection_expands_to_fill() {
        // 4 curves, 2 points each.
        let offsets = [0, 2, 4, 6, 8];
        let fills = [5, 5, 0, 9];
        assert_eq!(
            selected_mask_to_fills(&[0], Some(&fills), &offsets, AttrDomain::Curve),
            vec![0, 1]
        );
        assert_eq!(
            selected_mask_to_fills(&[4], Some(&fills), &offsets, AttrDomain::Point),
            vec![4, 5]
        );
        assert_eq!(
            selected_mask_to_fills(&[0], Some(&fills), &offsets, AttrDomain::Point),
            vec![0, 1, 2, 3]
        );
        assert_eq!(
            selected_mask_to_fills(&[1], None, &offsets, AttrDomain::Curve),
            vec![1]
        );
    }

    #[test]
    fn curves_to_shapes_and_separate() {
        let shapes = shapes_from_fill_ids(Some(&[0, 2, 0, 2]), 4);
        assert_eq!(curves_mask_to_shapes(&[3, 0], &shapes), vec![0, 1]);
        let mut ids = vec![1, 1, 2, 0, 2];
        separate_fill_ids(&mut ids, &[0, 1]);
        // Kept max is 1; changed ids 2 -> 2 (max+1), 0 untouched.
        assert_eq!(ids, vec![1, 1, 2, 0, 2]);
        let mut ids = vec![3, 3, 3, 1];
        separate_fill_ids(&mut ids, &[0]);
        assert_eq!(ids, vec![3, 4, 4, 5]);
        let mut ids = vec![0, 5];
        separate_fill_ids(&mut ids, &[0]);
        assert_eq!(ids, vec![0, 5]); // kept side unfilled: no-op
    }
}
