//! Rust port of upstream Blender file `source/blender/blenlib/intern/kdtree.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! KD-tree for nearest-neighbour search over points of dimension `D`
//! (`blender::KDTree<T>`, `T` = `float`/`float2`/`float3`/`float4`).
//! Build recursively splits the widest-spread dimension at its median
//! until a node holds at most `leaf_size` points; searches prune subtrees
//! whose splitting gap is farther than the best distance so far. Results
//! are indices into the caller's point span.
//!
//! Omissions (hence `written-partial`): parallel build
//! (`parallel_build_threads` kept as a formula only), block partitioning,
//! per-thread node pools and linear-allocator node packing are not
//! reproduced; this builds sequentially into a flat node arena with the
//! same query results. `calc_duplicates` is included.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/kdtree.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 915;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// `PARALLEL_BUILD_THRESHOLD`
pub const PARALLEL_BUILD_THRESHOLD: i64 = 10000;
/// `PARALLEL_BUILD_THRESHOLD_THREADS`
pub const PARALLEL_BUILD_THRESHOLD_THREADS: i32 = 4;
/// `PARALLEL_SUBTREE_GRAIN`
pub const PARALLEL_SUBTREE_GRAIN: i32 = 4096;
/// `NODE_BLOCK_SIZE`
pub const NODE_BLOCK_SIZE: i32 = 8192;
/// `NODE_MAX_BLOCKS`
pub const NODE_MAX_BLOCKS: i32 = 64;
/// `NODE_BLOCK_FRACTION`
pub const NODE_BLOCK_FRACTION: i32 = 8;
/// `PARTITION_BLOCK_SIZE`
pub const PARTITION_BLOCK_SIZE: i32 = 128;
/// `KDTree::LEAF_SIZE_DEFAULT`
pub const LEAF_SIZE_DEFAULT: usize = 32;

/// Threads a parallel build would use (`parallel_build_threads`):
/// fourth-root growth in point count. Formula kept; build is sequential.
pub fn parallel_build_threads(points_num: i64) -> i32 {
    let growth = ((points_num as f64) / (PARALLEL_BUILD_THRESHOLD as f64)).sqrt().sqrt();
    ((PARALLEL_BUILD_THRESHOLD_THREADS as f64 * growth).round() as i32).max(1)
}

/// One search result (`KDTree::Nearest`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    pub index: i32,
    pub distance_sq: f32,
}

#[derive(Clone, Copy, Debug)]
enum NodeKind {
    Leaf { start: usize, end: usize },
    /// Split along `dim`; left points have coord `<= left_max`, right
    /// points `>= right_min`; the gap holds no points (upstream stores
    /// the same two bounds so searches can skip the gap).
    Interior { dim: usize, left_max: f32, right_min: f32, low: usize, high: usize },
}

/// KD-tree over points (`blender::KDTree<T>`); points are copied here
/// (upstream borrows the span), result indices refer to the original span.
pub struct KdTree<const D: usize> {
    points: Vec<[f32; D]>,
    indices: Vec<i32>,
    nodes: Vec<NodeKind>,
    root: Option<usize>,
}

fn dist_sq<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    (0..D).map(|i| { let d = a[i] - b[i]; d * d }).sum()
}

impl<const D: usize> KdTree<D> {
    /// `KDTree(Span<T>, leaf_size)`
    pub fn new(points: &[[f32; D]], leaf_size: usize) -> Self {
        Self::from_indices(points, &(0..points.len() as i32).collect::<Vec<_>>(), leaf_size)
    }
    /// `KDTree(Span<T>, IndexMask, leaf_size)`
    pub fn from_mask(points: &[[f32; D]], mask: &[bool], leaf_size: usize) -> Self {
        let idx: Vec<i32> = mask.iter().enumerate()
            .filter(|(_, &m)| m).map(|(i, _)| i as i32).collect();
        Self::from_indices(points, &idx, leaf_size)
    }
    /// `KDTree(Span<T>, Span<int>, leaf_size)`
    pub fn from_indices(points: &[[f32; D]], indices: &[i32], leaf_size: usize) -> Self {
        let mut tree = KdTree { points: points.to_vec(), indices: indices.to_vec(),
                                nodes: Vec::new(), root: None };
        if !tree.indices.is_empty() {
            let n = tree.indices.len();
            tree.root = Some(tree.build(0, n, leaf_size.max(1)));
        }
        tree
    }
    pub fn len(&self) -> usize { self.indices.len() }
    pub fn is_empty(&self) -> bool { self.indices.is_empty() }
    pub fn point(&self, index: i32) -> [f32; D] { self.points[index as usize] }
    pub fn indices(&self) -> &[i32] { &self.indices }

    /// Median split on widest-spread dimension (`TreeBuilder::build`).
    fn build(&mut self, start: usize, end: usize, leaf_size: usize) -> usize {
        if end - start <= leaf_size {
            self.nodes.push(NodeKind::Leaf { start, end });
            return self.nodes.len() - 1;
        }
        let mut lo = [f32::INFINITY; D];
        let mut hi = [f32::NEG_INFINITY; D];
        for &idx in &self.indices[start..end] {
            let p = &self.points[idx as usize];
            for d in 0..D { lo[d] = lo[d].min(p[d]); hi[d] = hi[d].max(p[d]); }
        }
        let dim = (0..D).max_by(|&a, &b| (hi[a] - lo[a])
            .partial_cmp(&(hi[b] - lo[b])).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
        let mid = start + (end - start) / 2;
        let points = &self.points;
        self.indices[start..end].select_nth_unstable_by(mid - start, |&a, &b| {
            points[a as usize][dim].partial_cmp(&points[b as usize][dim])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let left_max = self.indices[start..mid].iter()
            .map(|&i| self.points[i as usize][dim]).fold(f32::NEG_INFINITY, f32::max);
        let right_min = self.indices[mid..end].iter()
            .map(|&i| self.points[i as usize][dim]).fold(f32::INFINITY, f32::min);
        let node_id = self.nodes.len();
        self.nodes.push(NodeKind::Leaf { start, end });
        let low = self.build(start, mid, leaf_size);
        let high = self.build(mid, end, leaf_size);
        self.nodes[node_id] = NodeKind::Interior { dim, left_max, right_min, low, high };
        node_id
    }

    /// Near/far child and gap distance to the far side for a query.
    fn order(&self, kind: &NodeKind, position: &[f32; D]) -> (usize, usize, f32) {
        match *kind {
            NodeKind::Interior { dim, left_max, right_min, low, high } => {
                let x = position[dim];
                if x <= left_max { (low, high, right_min - x) }
                else if x >= right_min { (high, low, x - left_max) }
                else if x - left_max <= right_min - x { (low, high, right_min - x) }
                else { (high, low, x - left_max) }
            }
            NodeKind::Leaf { .. } => unreachable!(),
        }
    }

    /// `KDTree::find_nearest`
    pub fn find_nearest(&self, position: &[f32; D], max_distance_sq: f32) -> Option<Nearest> {
        self.find_nearest_filtered(position, max_distance_sq, |_| true)
    }
    /// `KDTree::find_nearest_filtered`; only accepted points shrink radius.
    pub fn find_nearest_filtered<F: FnMut(i32) -> bool>(
        &self, position: &[f32; D], max_distance_sq: f32, mut filter: F) -> Option<Nearest> {
        let mut best = None;
        let mut radius_sq = max_distance_sq;
        if let Some(root) = self.root {
            self.search_nearest(root, position, &mut radius_sq, &mut best, &mut filter);
        }
        best
    }
    fn search_nearest<F: FnMut(i32) -> bool>(&self, node: usize, position: &[f32; D],
        radius_sq: &mut f32, best: &mut Option<Nearest>, filter: &mut F) {
        match self.nodes[node] {
            NodeKind::Leaf { start, end } => {
                for &idx in &self.indices[start..end] {
                    if !filter(idx) { continue; }
                    let d = dist_sq(position, &self.points[idx as usize]);
                    if d < *radius_sq || (best.is_none() && d <= *radius_sq) {
                        *radius_sq = d;
                        *best = Some(Nearest { index: idx, distance_sq: d });
                    }
                }
            }
            kind => {
                let (near, far, gap) = self.order(&kind, position);
                self.search_nearest(near, position, radius_sq, best, filter);
                if gap * gap <= *radius_sq {
                    self.search_nearest(far, position, radius_sq, best, filter);
                }
            }
        }
    }

    /// `KDTree::find_nearest_n`: up to `n` nearest, nearest first.
    pub fn find_nearest_n(&self, position: &[f32; D], max_distance_sq: f32, n: usize)
        -> Vec<Nearest> {
        let mut results = Vec::new();
        if n > 0 {
            if let Some(root) = self.root {
                self.search_n(root, position, max_distance_sq, n, &mut results);
            }
        }
        results
    }
    fn search_n(&self, node: usize, position: &[f32; D], max_sq: f32, n: usize,
                results: &mut Vec<Nearest>) {
        match self.nodes[node] {
            NodeKind::Leaf { start, end } => {
                for &idx in &self.indices[start..end] {
                    let d = dist_sq(position, &self.points[idx as usize]);
                    if d <= max_sq {
                        let pos = results.partition_point(|r| r.distance_sq <= d);
                        if pos < n {
                            results.insert(pos, Nearest { index: idx, distance_sq: d });
                            results.truncate(n);
                        }
                    }
                }
            }
            kind => {
                let (near, far, gap) = self.order(&kind, position);
                self.search_n(near, position, max_sq, n, results);
                let radius_sq = if results.len() >= n {
                    results.last().map_or(max_sq, |r| r.distance_sq)
                } else { max_sq };
                if gap * gap <= radius_sq {
                    self.search_n(far, position, max_sq, n, results);
                }
            }
        }
    }

    /// `KDTree::foreach_in_radius`, unspecified order.
    pub fn foreach_in_radius<F: FnMut(Nearest)>(&self, position: &[f32; D], radius: f32, f: &mut F) {
        if let Some(root) = self.root {
            self.search_radius(root, position, radius, f);
        }
    }
    fn search_radius<F: FnMut(Nearest)>(&self, node: usize, position: &[f32; D],
                                        radius: f32, f: &mut F) {
        match self.nodes[node] {
            NodeKind::Leaf { start, end } => {
                for &idx in &self.indices[start..end] {
                    let d = dist_sq(position, &self.points[idx as usize]);
                    if d <= radius * radius {
                        f(Nearest { index: idx, distance_sq: d });
                    }
                }
            }
            NodeKind::Interior { dim, left_max, right_min, low, high } => {
                let x = position[dim];
                if x - radius <= left_max { self.search_radius(low, position, radius, f); }
                if x + radius >= right_min { self.search_radius(high, position, radius, f); }
            }
        }
    }
    /// `KDTree::find_in_radius`, increasing distance.
    pub fn find_in_radius(&self, position: &[f32; D], radius: f32) -> Vec<Nearest> {
        let mut r = Vec::new();
        self.foreach_in_radius(position, radius, &mut |n| r.push(n));
        r.sort_by(|a, b| a.distance_sq.partial_cmp(&b.distance_sq)
            .unwrap_or(std::cmp::Ordering::Equal));
        r
    }
    /// `KDTree::count_in_radius`
    pub fn count_in_radius(&self, position: &[f32; D], radius: f32) -> usize {
        let mut c = 0;
        self.foreach_in_radius(position, radius, &mut |_| c += 1);
        c
    }
}

/// `blender::kdtree::calc_duplicates`: `r_duplicate_index[i]` gets the
/// representative (first-seen) index of the group of points within
/// `epsilon` of `indices[i]`; returns the number of distinct points.
pub fn calc_duplicates<const D: usize>(tree: &KdTree<D>, epsilon: f32,
    indices: &[i32], r_duplicate_index: &mut [i32]) -> i32 {
    let mut representatives: Vec<i32> = Vec::new();
    for (pos, &idx) in indices.iter().enumerate() {
        let p = tree.point(idx);
        let mut rep = None;
        tree.foreach_in_radius(&p, epsilon, &mut |near| {
            if rep.is_none() && representatives.contains(&near.index) {
                rep = Some(near.index);
            }
        });
        match rep {
            Some(r) => r_duplicate_index[pos] = r,
            None => { r_duplicate_index[pos] = idx; representatives.push(idx); }
        }
    }
    representatives.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<[f32; 3]> {
        vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,2.0,0.0],
             [5.0,5.0,5.0],[5.1,5.0,5.0],[-3.0,-3.0,-3.0]]
    }
    #[test]
    fn nearest_and_n() {
        let tree = KdTree::new(&sample(), 2);
        assert_eq!(tree.find_nearest(&[0.9,0.1,0.0], f32::MAX).unwrap().index, 1);
        assert!(tree.find_nearest(&[100.0,0.0,0.0], 1.0).is_none());
        let r = tree.find_nearest_n(&[5.0,5.0,5.0], f32::MAX, 2);
        assert_eq!((r[0].index, r[1].index), (3, 4));
    }
    #[test]
    fn radius_and_duplicates() {
        let pts = sample();
        let tree = KdTree::new(&pts, 2);
        assert_eq!(tree.count_in_radius(&[0.0,0.0,0.0], 1.5), 2);
        let r = tree.find_in_radius(&[0.0,0.0,0.0], 2.5);
        assert_eq!(r.iter().map(|n| n.index).collect::<Vec<_>>(), vec![0,1,2]);
        let indices: Vec<i32> = (0..6).collect();
        let mut dup = vec![-1; 6];
        assert_eq!(calc_duplicates(&tree, 0.2, &indices, &mut dup), 5);
        assert_eq!(dup[4], 3);
    }
    #[test]
    fn empty_mask_threads() {
        let empty: KdTree<3> = KdTree::new(&[], 4);
        assert!(empty.find_nearest(&[0.0;3], f32::MAX).is_none());
        let tree = KdTree::from_mask(&sample(), &[true,false,false,true,false,false], 1);
        assert_eq!(tree.find_nearest(&[4.0,4.0,4.0], f32::MAX).unwrap().index, 3);
        assert_eq!(parallel_build_threads(10000), 4);
    }
}
