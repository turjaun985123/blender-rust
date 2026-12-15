//! Merging point-cloud points by explicit group ids or by distance.
//! Selected points sharing a merge id collapse to one point whose
//! attributes are the group average (`id` keeps the first member's value);
//! unselected points pass through first, merged groups follow.
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/point_merge.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";
use std::collections::HashMap;
pub type Vec3 = [f32; 3];
#[derive(Clone, Default, Debug)]
pub struct PointCloud {
    pub positions: Vec<Vec3>,
    /// Generic f32 attributes, one value per point (position included separately).
    pub attrs: Vec<(String, Vec<f32>)>,
    pub ids: Option<Vec<i32>>,
}
impl PointCloud { pub fn len(&self) -> usize { self.positions.len() } pub fn is_empty(&self) -> bool { self.positions.is_empty() } }

/// Map merge ids (only for selected points) to dense group indices,
/// preserving first-appearance order. Returns (group per selected, count).
pub fn group_ids_to_indices(merge_ids: &[i32], selection: &[i32]) -> (Vec<i32>, usize) {
    let mut map: HashMap<i32, i32> = HashMap::new();
    let mut groups = Vec::with_capacity(selection.len());
    for &p in selection {
        let id = merge_ids[p as usize];
        let next = map.len() as i32;
        groups.push(*map.entry(id).or_insert(next));
    }
    let n = map.len(); (groups, n)
}
/// Group selected point indices by dense group: (offsets, grouped indices).
pub fn build_groups(point_groups: &[i32], groups_num: usize, selection: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let mut offsets = vec![0i32; groups_num + 1];
    for &g in point_groups { offsets[g as usize + 1] += 1; }
    for i in 0..groups_num { offsets[i + 1] += offsets[i]; }
    let mut grouped = vec![0i32; selection.len()];
    let mut cursor = offsets.clone();
    for (k, &g) in point_groups.iter().enumerate() {
        grouped[cursor[g as usize] as usize] = selection[k];
        cursor[g as usize] += 1;
    }
    (offsets, grouped)
}
fn mix_group<T: Copy>(src: &[T], members: &[i32], to_f32: impl Fn(T) -> f32) -> f32 {
    if members.is_empty() { return 0.0; }
    members.iter().map(|&i| to_f32(src[i as usize])).sum::<f32>() / members.len() as f32
}
pub fn merge_points(src: &PointCloud, selection: &[i32], merge_ids: &[i32],
                    allow_skip: &dyn Fn(&str) -> bool) -> PointCloud {
    let (point_groups, groups_num) = group_ids_to_indices(merge_ids, selection);
    let (offsets, grouped) = build_groups(&point_groups, groups_num, selection);
    let selected: std::collections::HashSet<i32> = selection.iter().cloned().collect();
    let unselected: Vec<i32> = (0..src.len() as i32).filter(|i| !selected.contains(i)).collect();
    let mut dst = PointCloud::default();
    for &i in &unselected { dst.positions.push(src.positions[i as usize]); }
    for g in 0..groups_num {
        let members = &grouped[offsets[g] as usize..offsets[g + 1] as usize];
        let mut p = [0.0; 3];
        for c in 0..3 { p[c] = mix_group(&src.positions, members, |v| v[c]); }
        dst.positions.push(p);
    }
    for (name, data) in &src.attrs {
        if allow_skip(name) { continue; }
        let mut out: Vec<f32> = unselected.iter().map(|&i| data[i as usize]).collect();
        // Constant (single-value) attributes stay constant without averaging.
        let constant = data.iter().all(|&v| v == data[0]);
        for g in 0..groups_num {
            let members = &grouped[offsets[g] as usize..offsets[g + 1] as usize];
            out.push(if constant && !data.is_empty() { data[0] } else { mix_group(data, members, |v| v) });
        }
        dst.attrs.push((name.clone(), out));
    }
    if let Some(ids) = &src.ids {
        if !allow_skip("id") {
            let mut out: Vec<i32> = unselected.iter().map(|&i| ids[i as usize]).collect();
            for g in 0..groups_num {
                let first = grouped[offsets[g] as usize];
                out.push(ids[first as usize]); // id is taken, not averaged
            }
            dst.ids = Some(out);
        }
    }
    dst
}
/// Duplicate roots via spatial hashing (stand-in for the KD-tree search):
/// each selected point within `merge_distance` of an earlier selected
/// point adopts that point's root, transitively through union-find.
pub fn calc_duplicates(positions: &[Vec3], selection: &[i32], merge_distance: f32) -> Vec<i32> {
    let n = positions.len();
    let mut parent: Vec<i32> = (0..n as i32).collect();
    fn find(parent: &mut [i32], mut x: i32) -> i32 {
        while parent[x as usize] != x { let p = parent[x as usize]; parent[x as usize] = parent[p as usize]; x = p; } x
    }
    let cell = merge_distance.max(1e-6);
    let key = |p: Vec3| [(p[0]/cell).floor() as i64, (p[1]/cell).floor() as i64, (p[2]/cell).floor() as i64];
    let mut grid: HashMap<[i64;3], Vec<i32>> = HashMap::new();
    let d2 = merge_distance * merge_distance;
    for &i in selection {
        let p = positions[i as usize]; let k = key(p);
        for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
            if let Some(bucket) = grid.get(&[k[0]+dx, k[1]+dy, k[2]+dz]) {
                for &j in bucket {
                    let q = positions[j as usize];
                    let dd = (p[0]-q[0]).powi(2)+(p[1]-q[1]).powi(2)+(p[2]-q[2]).powi(2);
                    if dd <= d2 {
                        let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                        if ri != rj { parent[ri.max(rj) as usize] = ri.min(rj); }
                    }
                }
            }
        }}}
        grid.entry(k).or_default().push(i);
    }
    (0..n as i32).map(|i| find(&mut parent, i)).collect()
}
pub fn point_merge_by_distance(src: &PointCloud, merge_distance: f32, selection: &[i32],
                               allow_skip: &dyn Fn(&str) -> bool) -> PointCloud {
    let roots = calc_duplicates(&src.positions, selection, merge_distance);
    merge_points(src, selection, &roots, allow_skip)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn merge_by_id_and_distance() {
        let src = PointCloud { positions: vec![[0.,0.,0.],[2.,0.,0.],[9.,0.,0.]],
            attrs: vec![("w".into(), vec![1.,3.,5.])], ids: Some(vec![10,11,12]) };
        let out = merge_points(&src, &[0,1], &[7,7,7], &|_| false);
        assert_eq!(out.positions, vec![[9.,0.,0.],[1.,0.,0.]]); // unselected first
        assert_eq!(out.attrs[0].1, vec![5.,2.]); assert_eq!(out.ids.unwrap(), vec![12,10]);
        let near = PointCloud { positions: vec![[0.,0.,0.],[0.05,0.,0.],[5.,0.,0.]], ..Default::default() };
        assert_eq!(point_merge_by_distance(&near, 0.1, &[0,1,2], &|_| false).len(), 2);
    }
}
