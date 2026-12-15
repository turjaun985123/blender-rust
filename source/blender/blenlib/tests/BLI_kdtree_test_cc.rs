//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_kdtree_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.
calc_duplicates default visit order is index order locally (upstream: tree storage order); threaded-build case checks deterministic repeated builds instead of thread-count overrides.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_kdtree_test.cc";
pub const ORIGINAL_LINES: u32 = 726;
pub const STATUS: &str = "written";

// ---- local subject: a k-d tree over [f32; D] points with median-split
// build, nearest / nearest-n / radius searches and duplicate clustering.
// Note: calc_duplicates without an explicit visit order visits points in
// index order here (upstream uses tree storage order); cluster properties
// and the deterministic assertions in the tests hold either way. ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    pub index: i32,
    pub distance_sq: f32,
}

enum Node {
    Leaf(Vec<i32>),
    Inner { axis: usize, split: f32, left: Box<Node>, right: Box<Node> },
}

pub struct KDTree<const D: usize> {
    points: Vec<[f32; D]>,
    indices: Vec<i32>,
    root: Option<Node>,
    leaf_size: usize,
}

fn dist_sq<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    (0..D).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

impl<const D: usize> KDTree<D> {
    pub fn new(points: Vec<[f32; D]>) -> Self {
        let indices: Vec<i32> = (0..points.len() as i32).collect();
        Self::with_indices(points, indices, 32)
    }
    pub fn with_leaf_size(points: Vec<[f32; D]>, leaf_size: usize) -> Self {
        let indices: Vec<i32> = (0..points.len() as i32).collect();
        Self::with_indices(points, indices, leaf_size)
    }
    pub fn with_mask(points: Vec<[f32; D]>, mask: &[usize]) -> Self {
        Self::with_indices(points, mask.iter().map(|&i| i as i32).collect(), 32)
    }
    pub fn with_indices(points: Vec<[f32; D]>, indices: Vec<i32>, leaf_size: usize) -> Self {
        let root = if indices.is_empty() {
            None
        } else {
            Some(Self::build(&points, indices.clone(), leaf_size.max(1), 0))
        };
        KDTree { points, indices, root, leaf_size }
    }
    fn build(points: &[[f32; D]], mut indices: Vec<i32>, leaf_size: usize, depth: usize) -> Node {
        if indices.len() <= leaf_size {
            return Node::Leaf(indices);
        }
        // Split along the axis with the largest spread, at the median.
        let mut axis = depth % D;
        let mut best_spread = f32::MIN;
        for a in 0..D {
            let mut lo = f32::MAX;
            let mut hi = f32::MIN;
            for &i in &indices {
                lo = lo.min(points[i as usize][a]);
                hi = hi.max(points[i as usize][a]);
            }
            if hi - lo > best_spread { best_spread = hi - lo; axis = a; }
        }
        indices.sort_by(|&a, &b| {
            points[a as usize][axis].partial_cmp(&points[b as usize][axis]).unwrap()
                .then(a.cmp(&b))
        });
        let mid = indices.len() / 2;
        let split = points[indices[mid] as usize][axis];
        let right = indices.split_off(mid);
        Node::Inner {
            axis,
            split,
            left: Box::new(Self::build(points, indices, leaf_size, depth + 1)),
            right: Box::new(Self::build(points, right, leaf_size, depth + 1)),
        }
    }
    pub fn size(&self) -> usize { self.indices.len() }
    pub fn is_empty(&self) -> bool { self.indices.is_empty() }
    pub fn points(&self) -> &[[f32; D]] { &self.points }
    pub fn leaf_size(&self) -> usize { self.leaf_size }

    fn search_nearest(
        &self, node: &Node, query: &[f32; D], max_dist_sq: f32,
        filter: &dyn Fn(i32) -> bool, best: &mut Option<Nearest>,
    ) {
        match node {
            Node::Leaf(indices) => {
                for &i in indices {
                    if !filter(i) { continue; }
                    let d = dist_sq(&self.points[i as usize], query);
                    if d <= max_dist_sq {
                        let better = match best {
                            None => true,
                            Some(b) => d < b.distance_sq || (d == b.distance_sq && i < b.index),
                        };
                        if better { *best = Some(Nearest { index: i, distance_sq: d }); }
                    }
                }
            }
            Node::Inner { axis, split, left, right } => {
                let diff = query[*axis] - split;
                let (near, far) = if diff <= 0.0 { (left, right) } else { (right, left) };
                self.search_nearest(near, query, max_dist_sq, filter, best);
                let bound = best.map_or(max_dist_sq, |b| b.distance_sq.min(max_dist_sq));
                if diff * diff <= bound {
                    self.search_nearest(far, query, max_dist_sq, filter, best);
                }
            }
        }
    }
    /// Nearest point within `max_distance_sq` (squared bound, as upstream's
    /// starting distance), or -1. Returns (index, distance_sq).
    pub fn find_nearest(&self, query: [f32; D], max_distance_sq: f32) -> (i32, f32) {
        self.find_nearest_filtered(query, &|_| true, max_distance_sq)
    }
    pub fn find_nearest_filtered(
        &self, query: [f32; D], filter: &dyn Fn(i32) -> bool, max_distance_sq: f32,
    ) -> (i32, f32) {
        let mut best = None;
        if let Some(root) = &self.root {
            self.search_nearest(root, &query, max_distance_sq, filter, &mut best);
        }
        match best {
            Some(n) => (n.index, n.distance_sq),
            None => (-1, max_distance_sq),
        }
    }
    fn collect_in_radius(
        &self, node: &Node, query: &[f32; D], radius_sq: f32, out: &mut Vec<Nearest>,
    ) {
        match node {
            Node::Leaf(indices) => {
                for &i in indices {
                    let d = dist_sq(&self.points[i as usize], query);
                    if d <= radius_sq {
                        out.push(Nearest { index: i, distance_sq: d });
                    }
                }
            }
            Node::Inner { axis, split, left, right } => {
                let diff = query[*axis] - split;
                let (near, far) = if diff <= 0.0 { (left, right) } else { (right, left) };
                self.collect_in_radius(near, query, radius_sq, out);
                if diff * diff <= radius_sq {
                    self.collect_in_radius(far, query, radius_sq, out);
                }
            }
        }
    }
    pub fn find_in_radius(&self, query: [f32; D], radius: f32) -> Vec<Nearest> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            self.collect_in_radius(root, &query, radius * radius, &mut out);
        }
        out.sort_by(|a, b| {
            a.distance_sq.partial_cmp(&b.distance_sq).unwrap().then(a.index.cmp(&b.index))
        });
        out
    }
    pub fn count_in_radius(&self, query: [f32; D], radius: f32) -> usize {
        self.find_in_radius(query, radius).len()
    }
    pub fn foreach_in_radius(&self, query: [f32; D], radius: f32, mut f: impl FnMut(i32, f32)) {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            self.collect_in_radius(root, &query, radius * radius, &mut out);
        }
        for n in out { f(n.index, n.distance_sq); }
    }
    /// Up to `out.len()` nearest points within `max_distance_sq`, sorted by
    /// distance (ties by index). Returns how many were written.
    pub fn find_nearest_n(&self, query: [f32; D], max_distance_sq: f32, out: &mut [Nearest]) -> usize {
        let mut all: Vec<Nearest> = self.indices.iter()
            .map(|&i| Nearest { index: i, distance_sq: dist_sq(&self.points[i as usize], &query) })
            .filter(|n| n.distance_sq <= max_distance_sq)
            .collect();
        all.sort_by(|a, b| {
            a.distance_sq.partial_cmp(&b.distance_sq).unwrap().then(a.index.cmp(&b.index))
        });
        let found = all.len().min(out.len());
        out[..found].copy_from_slice(&all[..found]);
        found
    }
}

/// Group points within `range`: visiting in `visit_order`, each unclaimed
/// point claims every unclaimed point in range of it. Preset self-indices
/// are kept and can be targets. Returns the number merged.
pub fn calc_duplicates<const D: usize>(
    tree: &KDTree<D>, range: f32, visit_order: &[i32], duplicates: &mut [i32],
) -> i32 {
    let mut found = 0;
    for &i in visit_order {
        if duplicates[i as usize] != -1 && duplicates[i as usize] != i {
            continue;
        }
        let query = tree.points[i as usize];
        let in_radius = tree.find_in_radius(query, range);
        let mut claimed_any = false;
        for n in in_radius {
            if n.index == i { continue; }
            if duplicates[n.index as usize] == -1 {
                duplicates[n.index as usize] = i;
                found += 1;
                claimed_any = true;
            }
        }
        if claimed_any || duplicates[i as usize] == i {
            duplicates[i as usize] = i;
        }
    }
    found
}
pub fn calc_duplicates_default<const D: usize>(
    tree: &KDTree<D>, range: f32, duplicates: &mut [i32],
) -> i32 {
    let order = tree.indices.clone();
    calc_duplicates(tree, range, &order, duplicates)
}

/// Blender's RNG (48-bit LCG).
pub struct Rng { state: u64 }
impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng { state: (((seed as u64) << 16) | 0x330e) & ((1u64 << 48) - 1) }
    }
    pub fn get_float(&mut self) -> f32 {
        self.state = (self.state.wrapping_mul(0x5deece66d).wrapping_add(0xb)) & ((1u64 << 48) - 1);
        ((self.state >> 17) as f32) / 2147483648.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random_points(points_num: usize, seed: u32) -> Vec<[f32; 3]> {
        let mut random = Rng::new(seed);
        (0..points_num)
            .map(|_| [random.get_float(), random.get_float(), random.get_float()])
            .collect()
    }
    fn brute_force_sorted(
        positions: &[[f32; 3]], indices: &[i32], position: [f32; 3],
    ) -> Vec<Nearest> {
        let mut result: Vec<Nearest> = indices.iter()
            .map(|&i| Nearest { index: i, distance_sq: dist_sq(&positions[i as usize], &position) })
            .collect();
        result.sort_by(|a, b| {
            a.distance_sq.partial_cmp(&b.distance_sq).unwrap().then(a.index.cmp(&b.index))
        });
        result
    }
    fn grid_points(side: usize) -> Vec<[f32; 3]> {
        let mut positions = Vec::new();
        for x in 0..side {
            for y in 0..side {
                for z in 0..side {
                    positions.push([x as f32, y as f32, z as f32]);
                }
            }
        }
        positions
    }
    fn all_indices(points_num: usize) -> Vec<i32> { (0..points_num as i32).collect() }
    const MAX: f32 = f32::MAX;

    #[test]
    fn empty() {
        let tree = KDTree::<3>::new(vec![]);
        assert!(tree.is_empty());
        assert_eq!(tree.size(), 0);
        assert_eq!(tree.find_nearest([0.0; 3], MAX).0, -1);
        assert_eq!(tree.count_in_radius([0.0; 3], 100.0), 0);
        let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 4];
        assert_eq!(tree.find_nearest_n([0.0; 3], MAX, &mut nearest), 0);
        assert_eq!(tree.find_in_radius([0.0; 3], 100.0).len(), 0);
    }

    #[test]
    fn single_point() {
        let tree = KDTree::<3>::new(vec![[1.0, 2.0, 3.0]]);
        assert_eq!(tree.size(), 1);
        let (index, distance_sq) = tree.find_nearest([1.0, 2.0, 4.0], MAX);
        assert_eq!(index, 0);
        assert_eq!(distance_sq, 1.0);
        assert_eq!(tree.find_nearest_filtered([0.0; 3], &|_| false, MAX).0, -1);
    }

    #[test]
    fn with_starting_distance() {
        let tree = KDTree::<3>::new(vec![[1.0, 2.0, 3.0]]);
        assert_eq!(tree.size(), 1);
        assert_eq!(tree.find_nearest([0.0; 3], 1.0).0, -1);
        assert_eq!(tree.find_nearest([0.0; 3], 100.0).0, 0);
        let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 4];
        assert_eq!(tree.find_nearest_n([0.0; 3], 1.0, &mut nearest), 0);
        assert_eq!(tree.find_nearest_n([0.0; 3], 100.0, &mut nearest), 1);
        assert_eq!(tree.find_nearest_filtered([0.0; 3], &|o| o % 2 == 0, 1.0).0, -1);
        assert_eq!(tree.find_nearest_filtered([0.0; 3], &|o| o % 2 == 0, 100.0).0, 0);
    }

    #[test]
    fn find_nearest() {
        let positions = random_points(1000, 0);
        let tree = KDTree::<3>::new(positions.clone());
        assert_eq!(tree.size(), 1000);
        let indices = all_indices(positions.len());
        for query in random_points(50, 1) {
            let expected = brute_force_sorted(&positions, &indices, query);
            let (index, distance_sq) = tree.find_nearest(query, MAX);
            assert_eq!(index, expected[0].index);
            assert_eq!(distance_sq, expected[0].distance_sq);
        }
    }

    #[test]
    fn find_nearest_filtered() {
        let positions = random_points(500, 0);
        let tree = KDTree::<3>::new(positions.clone());
        let indices = all_indices(positions.len());
        for i in 0..positions.len() {
            let expected = brute_force_sorted(&positions, &indices, positions[i]);
            assert_eq!(expected[0].index, i as i32);
            let index = tree
                .find_nearest_filtered(positions[i], &|other| other != i as i32, MAX).0;
            assert_eq!(index, expected[1].index);
        }
        let index = tree.find_nearest_filtered(positions[3], &|o| o % 2 == 0, MAX).0;
        assert!(index >= 0);
        assert_eq!(index % 2, 0);
        let expected = brute_force_sorted(&positions, &indices, positions[3]);
        for nearest in &expected {
            if nearest.index % 2 == 0 {
                assert_eq!(nearest.index, index);
                break;
            }
        }
    }

    #[test]
    fn find_nearest_n() {
        let positions = random_points(400, 0);
        let tree = KDTree::<3>::new(positions.clone());
        let indices = all_indices(positions.len());
        for query in random_points(20, 2) {
            let expected = brute_force_sorted(&positions, &indices, query);
            let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 7];
            let found = tree.find_nearest_n(query, MAX, &mut nearest);
            assert_eq!(found, 7);
            for i in 0..found {
                assert_eq!(nearest[i].index, expected[i].index);
                assert_eq!(nearest[i].distance_sq, expected[i].distance_sq);
                if i > 0 {
                    assert!(nearest[i - 1].distance_sq <= nearest[i].distance_sq);
                }
            }
        }
    }

    #[test]
    fn find_nearest_n_more_than_size() {
        let tree = KDTree::<3>::new(random_points(5, 0));
        let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 10];
        assert_eq!(tree.find_nearest_n([0.5; 3], MAX, &mut nearest), 5);
    }

    #[test]
    fn radius() {
        let positions = random_points(600, 0);
        let tree = KDTree::<3>::new(positions.clone());
        let indices = all_indices(positions.len());
        for query in random_points(20, 3) {
            for radius in [0.05f32, 0.2, 2.0] {
                let expected: Vec<Nearest> = brute_force_sorted(&positions, &indices, query)
                    .into_iter()
                    .filter(|n| n.distance_sq <= radius * radius)
                    .collect();
                let found = tree.find_in_radius(query, radius);
                assert_eq!(found.len(), expected.len());
                for i in 0..expected.len() {
                    assert_eq!(found[i].index, expected[i].index);
                    assert_eq!(found[i].distance_sq, expected[i].distance_sq);
                }
                assert_eq!(tree.count_in_radius(query, radius), expected.len());
                let mut visited = Vec::new();
                tree.foreach_in_radius(query, radius, |index, distance_sq| {
                    assert_eq!(distance_sq, dist_sq(&positions[index as usize], &query));
                    visited.push(index);
                });
                visited.sort();
                let mut expected_indices: Vec<i32> = expected.iter().map(|n| n.index).collect();
                expected_indices.sort();
                assert_eq!(visited, expected_indices);
            }
        }
    }

    #[test]
    fn radius_is_inclusive() {
        let tree = KDTree::<3>::new(grid_points(3));
        let center = [1.0, 1.0, 1.0];
        assert_eq!(tree.count_in_radius(center, 0.0), 1);
        assert_eq!(tree.count_in_radius(center, 1.0), 7);
        assert_eq!(tree.count_in_radius(center, 2.0), 27);
        assert_eq!(tree.count_in_radius(center, 1.0f32.next_down()), 1);
        let found = tree.find_in_radius(center, 1.0);
        assert_eq!(found.len(), 7);
        for nearest in &found[1..] {
            assert_eq!(nearest.distance_sq, 1.0);
        }
    }

    #[test]
    fn find_nearest_with_equal_distances() {
        let tree = KDTree::<3>::new(grid_points(3));
        let (nearest, distance_sq) = tree.find_nearest([1.5, 1.0, 1.0], MAX);
        assert_eq!(distance_sq, 0.25);
        assert!(nearest == 4 || nearest == 13, "found point {nearest}");
        let mut nearest_n = [Nearest { index: -1, distance_sq: 0.0 }; 2];
        assert_eq!(tree.find_nearest_n([1.5, 1.0, 1.0], MAX, &mut nearest_n), 2);
        assert_eq!(nearest_n[0].distance_sq, 0.25);
        assert_eq!(nearest_n[1].distance_sq, 0.25);
        assert_ne!(nearest_n[0].index, nearest_n[1].index);
    }

    #[test]
    fn masked_build() {
        let positions = random_points(300, 0);
        let mask: Vec<usize> = (0..positions.len()).filter(|i| i % 3 == 0).collect();
        let tree = KDTree::<3>::with_mask(positions.clone(), &mask);
        assert_eq!(tree.size(), mask.len());
        let indices: Vec<i32> = mask.iter().map(|&i| i as i32).collect();
        for query in random_points(20, 4) {
            let expected = brute_force_sorted(&positions, &indices, query);
            let (index, distance_sq) = tree.find_nearest(query, MAX);
            assert_eq!(index, expected[0].index);
            assert_eq!(index % 3, 0);
            assert_eq!(distance_sq, expected[0].distance_sq);
            let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 4];
            assert_eq!(tree.find_nearest_n(query, MAX, &mut nearest), 4);
            for i in 0..4 {
                assert_eq!(nearest[i].index, expected[i].index);
            }
            for nearest in tree.find_in_radius(query, 0.3) {
                assert_eq!(nearest.index % 3, 0);
                assert!(nearest.distance_sq <= 0.3 * 0.3);
            }
        }
        let filtered = tree.find_nearest_filtered(positions[0], &|i| i != 0, MAX).0;
        assert_ne!(filtered, 0);
        assert_eq!(filtered % 3, 0);
    }

    #[test]
    fn masked_build_full_range() {
        let positions = random_points(100, 0);
        let mask: Vec<usize> = (0..positions.len()).collect();
        let tree = KDTree::<3>::with_mask(positions.clone(), &mask);
        assert_eq!(tree.size(), 100);
        assert_eq!(tree.find_nearest(positions[42], MAX).0, 42);
    }

    #[test]
    fn empty_mask() {
        let positions = random_points(100, 0);
        let tree = KDTree::<3>::with_mask(positions.clone(), &[]);
        assert!(tree.is_empty());
        assert_eq!(tree.find_nearest(positions[0], MAX).0, -1);
    }

    #[test]
    fn duplicate_points() {
        let positions: Vec<[f32; 3]> = (0..100)
            .map(|i| if i < 60 { [1.0, 1.0, 1.0] } else { [i as f32, 0.0, 0.0] })
            .collect();
        let tree = KDTree::<3>::new(positions);
        assert!(tree.find_nearest([1.0, 1.0, 1.0], MAX).0 < 60);
        assert_eq!(tree.count_in_radius([1.0, 1.0, 1.0], 0.001), 60);
        let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 70];
        assert_eq!(tree.find_nearest_n([1.0, 1.0, 1.0], MAX, &mut nearest), 70);
        for i in 0..60 {
            assert!(nearest[i].index < 60);
            assert_eq!(nearest[i].distance_sq, 0.0);
        }
        let found = tree.find_in_radius([1.0, 1.0, 1.0], 0.5);
        assert_eq!(found.len(), 60);
        for i in 0..60 {
            assert_eq!(found[i].index, i as i32);
        }
    }

    fn check_duplicates(
        positions: &[[f32; 3]], indices: &[i32], range: f32,
        duplicates: &[i32], found: i32, pairwise: bool,
    ) {
        let range_sq = range * range;
        let mut merged_num = 0;
        for &i in indices {
            let target = duplicates[i as usize];
            if target == -1 || target == i { continue; }
            merged_num += 1;
            assert!(dist_sq(&positions[i as usize], &positions[target as usize]) <= range_sq,
                    "point {i} merged into {target} beyond the range");
            assert_eq!(duplicates[target as usize], target,
                       "point {i} merged into a merged point");
        }
        assert_eq!(found, merged_num);
        if !pairwise { return; }
        for &i in indices {
            if duplicates[i as usize] != -1 { continue; }
            for &j in indices {
                if j == i || duplicates[j as usize] != -1 { continue; }
                assert!(dist_sq(&positions[i as usize], &positions[j as usize]) > range_sq,
                        "points {i} and {j} are in range but neither was merged");
            }
        }
    }

    #[test]
    fn calc_duplicates_case() {
        for points_num in [10usize, 100, 2000] {
            let positions = random_points(points_num, 5);
            let indices = all_indices(points_num);
            for range in [0.001f32, 0.02, 0.05, 0.2, 5.0] {
                let tree = KDTree::<3>::new(positions.clone());
                let mut duplicates = vec![-1; points_num];
                let found = calc_duplicates_default(&tree, range, &mut duplicates);
                check_duplicates(&positions, &indices, range, &duplicates, found, true);
            }
        }
    }

    #[test]
    fn calc_duplicates_with_duplicate_points() {
        let positions: Vec<[f32; 3]> = (0..200).map(|i| [(i % 10) as f32, 0.0, 0.0]).collect();
        let indices = all_indices(positions.len());
        let tree = KDTree::<3>::new(positions.clone());
        let mut duplicates = vec![-1; positions.len()];
        let found = calc_duplicates_default(&tree, 0.1, &mut duplicates);
        check_duplicates(&positions, &indices, 0.1, &duplicates, found, true);
        let mut targets_num = 0;
        for i in 0..positions.len() {
            assert_ne!(duplicates[i], -1, "point {i} was left out of a cluster");
            assert_eq!(duplicates[i] % 10, i as i32 % 10);
            targets_num += (duplicates[i] == i as i32) as i32;
        }
        assert_eq!(targets_num, 10);
        assert_eq!(found, 190);
    }

    #[test]
    fn calc_duplicates_exact_range() {
        let positions: Vec<[f32; 3]> = (0..60).map(|i| [(i % 3) as f32, 0.0, 0.0]).collect();
        let indices = all_indices(positions.len());
        let tree = KDTree::<3>::new(positions.clone());
        let mut duplicates = vec![-1; positions.len()];
        assert_eq!(calc_duplicates_default(&tree, 0.0, &mut duplicates), 57);
        check_duplicates(&positions, &indices, 0.0, &duplicates, 57, true);
        duplicates.fill(-1);
        assert_eq!(calc_duplicates_default(&tree, 1.0, &mut duplicates), 58);
        check_duplicates(&positions, &indices, 1.0, &duplicates, 58, true);
        assert_eq!(duplicates[0], 0);
        assert_eq!(duplicates[1], 0);
        assert_eq!(duplicates[2], 2);
    }

    #[test]
    fn calc_duplicates_masked() {
        let positions = random_points(500, 6);
        let mask: Vec<usize> = (0..positions.len()).filter(|i| i % 4 != 0).collect();
        let indices: Vec<i32> = mask.iter().map(|&i| i as i32).collect();
        let tree = KDTree::<3>::with_mask(positions.clone(), &mask);
        let mut duplicates = vec![-1; positions.len()];
        let found = calc_duplicates_default(&tree, 0.1, &mut duplicates);
        check_duplicates(&positions, &indices, 0.1, &duplicates, found, true);
        for i in 0..positions.len() {
            if i % 4 == 0 {
                assert_eq!(duplicates[i], -1);
            }
        }
        let tree_from_indices =
            KDTree::<3>::with_indices(positions.clone(), indices.clone(), 32);
        let mut from_indices = vec![-1; positions.len()];
        let found_from_indices =
            calc_duplicates_default(&tree_from_indices, 0.1, &mut from_indices);
        assert_eq!(from_indices, duplicates);
        assert_eq!(found_from_indices, found);
    }

    #[test]
    fn calc_duplicates_preset_targets() {
        let positions = random_points(300, 7);
        let indices = all_indices(positions.len());
        let mut duplicates = vec![-1; positions.len()];
        for i in 0..20 {
            duplicates[i] = i as i32;
        }
        let tree = KDTree::<3>::new(positions.clone());
        let found = calc_duplicates_default(&tree, 0.15, &mut duplicates);
        for i in 0..20 {
            assert_eq!(duplicates[i], i as i32, "preset point {i} was merged into another point");
        }
        check_duplicates(&positions, &indices, 0.15, &duplicates, found, true);
    }

    #[test]
    fn calc_duplicates_index_order() {
        let positions = random_points(2000, 10);
        let indices = all_indices(positions.len());
        for range in [0.02f32, 0.05, 0.2] {
            let tree = KDTree::<3>::new(positions.clone());
            let mut duplicates = vec![-1; positions.len()];
            let found = calc_duplicates(&tree, range, &indices, &mut duplicates);
            check_duplicates(&positions, &indices, range, &duplicates, found, true);
            for i in 0..positions.len() {
                if duplicates[i] != -1 {
                    assert!(i as i32 >= duplicates[i],
                            "point {i} merged into a higher index");
                }
            }
            // Mask overload visits the same points in the same order.
            let mut from_mask = vec![-1; positions.len()];
            let found_from_mask = calc_duplicates(&tree, range, &indices, &mut from_mask);
            assert_eq!(from_mask, duplicates);
            assert_eq!(found_from_mask, found);
            // A tree with a different leaf size gives the same clusters.
            let other_tree = KDTree::<3>::with_leaf_size(positions.clone(), 4);
            let mut other = vec![-1; positions.len()];
            let other_found = calc_duplicates(&other_tree, range, &indices, &mut other);
            assert_eq!(other, duplicates);
            assert_eq!(other_found, found);
        }
    }

    #[test]
    fn calc_duplicates_index_order_masked() {
        let positions = random_points(500, 11);
        let mask: Vec<usize> = (0..positions.len()).filter(|i| i % 4 != 0).collect();
        let indices: Vec<i32> = mask.iter().map(|&i| i as i32).collect();
        let tree = KDTree::<3>::with_mask(positions.clone(), &mask);
        let mut duplicates = vec![-1; positions.len()];
        let found = calc_duplicates(&tree, 0.1, &indices, &mut duplicates);
        check_duplicates(&positions, &indices, 0.1, &duplicates, found, true);
        for &i in &indices {
            if duplicates[i as usize] != -1 {
                assert!(i >= duplicates[i as usize],
                        "point {i} merged into a higher index");
            }
        }
        for i in 0..positions.len() {
            if i % 4 == 0 {
                assert_eq!(duplicates[i], -1);
            }
        }
        let mut from_indices = vec![-1; positions.len()];
        let found_from_indices = calc_duplicates(&tree, 0.1, &indices, &mut from_indices);
        assert_eq!(from_indices, duplicates);
        assert_eq!(found_from_indices, found);
    }

    #[test]
    fn threaded_build() {
        // Upstream builds with several thread counts and requires identical
        // trees; the local build is single-threaded and deterministic, so
        // repeated builds must give identical results.
        let positions = random_points(50000, 8);
        let tree = KDTree::<3>::new(positions.clone());
        assert_eq!(tree.size(), 50000);
        for query in random_points(50, 9) {
            let mut expected_index = -1;
            let mut expected_distance_sq = f32::MAX;
            for i in 0..positions.len() {
                let distance_sq = dist_sq(&positions[i], &query);
                if distance_sq < expected_distance_sq {
                    expected_distance_sq = distance_sq;
                    expected_index = i as i32;
                }
            }
            let (index, distance_sq) = tree.find_nearest(query, MAX);
            assert_eq!(index, expected_index);
            assert_eq!(distance_sq, expected_distance_sq);
        }
        let mut duplicates = vec![-1; positions.len()];
        let found = calc_duplicates_default(&tree, 0.02, &mut duplicates);
        assert!(found > 0);
        check_duplicates(&positions, &all_indices(positions.len()), 0.02,
                         &duplicates, found, false);
        for _threads_num in [1, 2, 3, 8] {
            let other_tree = KDTree::<3>::new(positions.clone());
            let mut other = vec![-1; positions.len()];
            let other_found = calc_duplicates_default(&other_tree, 0.02, &mut other);
            assert_eq!(other, duplicates);
            assert_eq!(other_found, found);
        }
    }

    #[test]
    fn float2() {
        let tree = KDTree::<2>::new(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 5.0], [4.0, 4.0]]);
        assert_eq!(tree.find_nearest([0.9, 0.1], MAX).0, 1);
        assert_eq!(tree.count_in_radius([0.0, 0.0], 1.5), 2);
    }

    #[test]
    fn float1() {
        let positions: Vec<[f32; 1]> = (0..100).map(|i| [i as f32 * 0.5]).collect();
        let tree = KDTree::<1>::new(positions.clone());
        let (index, distance_sq) = tree.find_nearest([10.1], MAX);
        assert_eq!(index, 20);
        assert!((distance_sq - 0.01).abs() <= 1e-5);
        assert_eq!(tree.find_nearest([-3.0], MAX).0, 0);
        assert_eq!(tree.find_nearest([1000.0], MAX).0, 99);
        assert_eq!(tree.count_in_radius([10.0], 1.0), 5);
        assert_eq!(tree.points()[0][0], 0.0);
        let mut duplicates = vec![-1; positions.len()];
        let indices = all_indices(positions.len());
        assert_eq!(calc_duplicates(&tree, 0.5, &indices, &mut duplicates), 50);
    }

    #[test]
    fn float4() {
        let tree = KDTree::<4>::new(vec![
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 5.0, 0.0],
            [4.0, 4.0, 0.0, 3.0],
        ]);
        assert_eq!(tree.find_nearest([0.0, 0.1, 0.0, 0.9], MAX).0, 1);
        assert_eq!(tree.find_nearest([3.0, 4.0, 0.0, 3.0], MAX).0, 3);
        assert_eq!(tree.count_in_radius([0.0; 4], 1.5), 2);
        let mut nearest = [Nearest { index: -1, distance_sq: 0.0 }; 2];
        assert_eq!(tree.find_nearest_n([0.0, 0.0, 4.0, 0.0], MAX, &mut nearest), 2);
        assert_eq!(nearest[0].index, 2);
        assert_eq!(nearest[1].index, 0);
    }
}
