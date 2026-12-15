//! Reordering geometry elements by explicit index maps (new index per old
//! element, -1 = drop), plus grouped sorting helpers used to sort by
//! attribute weights / group identifiers.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/reorder.cc";
pub const ORIGINAL_LINES: u32 = 550;
pub const STATUS: &str = "written";
use std::collections::HashMap;
pub type Vec3 = [f32; 3];
/// Invert a permutation; dropped (-1) entries stay -1 in the inverse slots
/// that no old element maps to.
pub fn invert_permutation(map: &[i32], new_size: usize) -> Vec<i32> {
    let mut inv = vec![-1; new_size];
    for (old, &new) in map.iter().enumerate() {
        if new >= 0 { inv[new as usize] = old as i32; }
    } inv
}
fn gather_by_inverse<T: Clone + Default>(data: &[T], inv: &[i32]) -> Vec<T> {
    inv.iter().map(|&old| if old >= 0 { data[old as usize].clone() } else { T::default() }).collect()
}
fn gather_attrs(attrs: &[(String, Vec<f32>)], inv: &[i32]) -> Vec<(String, Vec<f32>)> {
    attrs.iter().map(|(n,d)| (n.clone(), gather_by_inverse(d, inv))).collect()
}
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub positions: Vec<Vec3>, pub edges: Vec<[i32;2]>, pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>, pub vert_attrs: Vec<(String, Vec<f32>)>,
    pub edge_attrs: Vec<(String, Vec<f32>)>, pub face_attrs: Vec<(String, Vec<f32>)>,
    pub corner_attrs: Vec<(String, Vec<f32>)> }
impl Mesh { pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)} }
#[derive(Clone, Default, Debug)]
pub struct Curves { pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct PointCloud { pub positions: Vec<Vec3>, pub attrs: Vec<(String, Vec<f32>)> }
#[derive(Clone, Default, Debug)]
pub struct Instances { pub transforms: Vec<[[f32;4];4]>, pub reference_ids: Vec<i32>,
    pub attrs: Vec<(String, Vec<f32>)> }

/// Reorder grouped elements: `group_map[old_group] = new_group`.
/// Returns (new_offsets, element inverse map).
pub fn reorder_attributes_group_to_group(offsets: &[i32], group_map: &[i32], new_groups: usize)
    -> (Vec<i32>, Vec<i32>) {
    let group_inv = invert_permutation(group_map, new_groups);
    let mut new_offsets = vec![0];
    let mut element_inv = Vec::new();
    for &old_group in &group_inv {
        if old_group < 0 { new_offsets.push(*new_offsets.last().unwrap()); continue; }
        let r = offsets[old_group as usize]..offsets[old_group as usize+1];
        element_inv.extend(r.clone());
        new_offsets.push(new_offsets.last().unwrap() + (r.end - r.start));
    }
    (new_offsets, element_inv)
}
pub fn copy_and_reorder_mesh_verts(src: &Mesh, vert_map: &[i32], new_verts: usize) -> (Vec<Vec3>, Vec<(String,Vec<f32>)>) {
    let inv = invert_permutation(vert_map, new_verts);
    (gather_by_inverse(&src.positions, &inv), gather_attrs(&src.vert_attrs, &inv))
}
pub fn copy_and_reorder_mesh(src: &Mesh, vert_map: &[i32], edge_map: &[i32], face_map: &[i32]) -> Mesh {
    let new_verts = vert_map.iter().filter(|&&v| v >= 0).count();
    let (positions, vert_attrs) = copy_and_reorder_mesh_verts(src, vert_map, new_verts);
    let new_edges = edge_map.iter().filter(|&&v| v >= 0).count();
    let edge_inv = invert_permutation(edge_map, new_edges);
    let edges: Vec<[i32;2]> = edge_inv.iter().map(|&old| {
        let e = src.edges[old as usize];
        [vert_map[e[0] as usize], vert_map[e[1] as usize]]
    }).collect();
    let new_faces = face_map.iter().filter(|&&v| v >= 0).count();
    let (face_offsets, corner_inv) = reorder_attributes_group_to_group(&src.face_offsets, face_map, new_faces);
    let corner_verts: Vec<i32> = corner_inv.iter()
        .map(|&c| vert_map[src.corner_verts[c as usize] as usize]).collect();
    Mesh { positions, edges, corner_verts, face_offsets, vert_attrs,
           edge_attrs: gather_attrs(&src.edge_attrs, &edge_inv),
           face_attrs: gather_attrs(&src.face_attrs, &invert_permutation(face_map, new_faces)),
           corner_attrs: gather_attrs(&src.corner_attrs, &corner_inv) }
}
pub fn reorder_mesh(src: &Mesh, vert_map: &[i32], edge_map: &[i32], face_map: &[i32]) -> Mesh {
    copy_and_reorder_mesh(src, vert_map, edge_map, face_map)
}
pub fn copy_and_reorder_points(src: &PointCloud, map: &[i32]) -> PointCloud {
    let n = map.iter().filter(|&&v| v >= 0).count();
    let inv = invert_permutation(map, n);
    PointCloud { positions: gather_by_inverse(&src.positions, &inv), attrs: gather_attrs(&src.attrs, &inv) }
}
pub fn reorder_points(src: &PointCloud, map: &[i32]) -> PointCloud { copy_and_reorder_points(src, map) }
pub fn copy_and_reorder_curves(src: &Curves, curve_map: &[i32]) -> Curves {
    let n = curve_map.iter().filter(|&&v| v >= 0).count();
    let (offsets, point_inv) = reorder_attributes_group_to_group(&src.offsets, curve_map, n);
    let curve_inv = invert_permutation(curve_map, n);
    Curves { positions: gather_by_inverse(&src.positions, &point_inv), offsets,
             cyclic: gather_by_inverse(&src.cyclic, &curve_inv),
             point_attrs: gather_attrs(&src.point_attrs, &point_inv),
             curve_attrs: gather_attrs(&src.curve_attrs, &curve_inv) }
}
pub fn reorder_curves_geometry(src: &Curves, curve_map: &[i32]) -> Curves { copy_and_reorder_curves(src, curve_map) }
pub fn copy_and_reorder_instances(src: &Instances, map: &[i32]) -> Instances {
    let n = map.iter().filter(|&&v| v >= 0).count();
    let inv = invert_permutation(map, n);
    Instances { transforms: gather_by_inverse(&src.transforms, &inv),
                reference_ids: gather_by_inverse(&src.reference_ids, &inv),
                attrs: gather_attrs(&src.attrs, &inv) }
}
pub fn reorder_instances(src: &Instances, map: &[i32]) -> Instances { copy_and_reorder_instances(src, map) }

/// Stable grouped sort: indices sorted by (group, weight).
pub fn grouped_sort(groups: &[i32], weights: &[f32]) -> Vec<i32> {
    let mut idx: Vec<i32> = (0..groups.len() as i32).collect();
    idx.sort_by(|&a,&b| groups[a as usize].cmp(&groups[b as usize])
        .then(weights[a as usize].partial_cmp(&weights[b as usize]).unwrap_or(std::cmp::Ordering::Equal)));
    idx
}
pub fn sort_indices_by_weights(weights: &[f32], descending: bool) -> Vec<i32> {
    let mut idx: Vec<i32> = (0..weights.len() as i32).collect();
    idx.sort_by(|&a,&b| {
        let ord = weights[a as usize].partial_cmp(&weights[b as usize]).unwrap_or(std::cmp::Ordering::Equal);
        if descending { ord.reverse() } else { ord }
    }); idx
}
/// Dense indices for arbitrary identifiers, first-appearance order.
pub fn identifiers_to_indices(ids: &[i32]) -> (Vec<i32>, usize) {
    let mut map: HashMap<i32,i32> = HashMap::new();
    let out = ids.iter().map(|&id| { let n = map.len() as i32; *map.entry(id).or_insert(n) }).collect();
    let n = map.len(); (out, n)
}
/// Point indices grouped by group id: (offsets, grouped point indices).
pub fn find_points_by_group_index(group_ids: &[i32], groups_num: usize) -> (Vec<i32>, Vec<i32>) {
    let mut offsets = vec![0i32; groups_num+1];
    for &g in group_ids { if g >= 0 { offsets[g as usize+1] += 1; } }
    for i in 0..groups_num { offsets[i+1] += offsets[i]; }
    let mut grouped = vec![0; offsets[groups_num] as usize];
    let mut cursor = offsets.clone();
    for (i,&g) in group_ids.iter().enumerate() {
        if g >= 0 { grouped[cursor[g as usize] as usize] = i as i32; cursor[g as usize] += 1; }
    }
    (offsets, grouped)
}
/// Convert a sort order (new position -> old index) into an index map
/// (old index -> new position) suitable for the reorder functions.
pub fn order_to_map(order: &[i32]) -> Vec<i32> { invert_permutation(order, order.len()) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn reorder_mesh_and_sort() {
        let mesh = Mesh { positions: vec![[0.;3],[1.,0.,0.],[2.,0.,0.]],
            edges: vec![[0,1],[1,2]], corner_verts: vec![0,1,2], face_offsets: vec![0,3],
            ..Default::default() };
        let out = reorder_mesh(&mesh, &[2,0,1], &[1,0], &[0]);
        assert_eq!(out.positions[0], [1.,0.,0.]);
        assert_eq!(out.corner_verts, vec![2,0,1]);
        assert_eq!(sort_indices_by_weights(&[3.,1.,2.], false), vec![1,2,0]);
        let (ids, n) = identifiers_to_indices(&[9,4,9]);
        assert_eq!((ids, n), (vec![0,1,0], 2));
    }
}
