//! Static KD-tree over f32 points (upstream `BLI_kdtree_new.hh`).
//! Median-split tree with leaf buckets; queries prune by split plane.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_kdtree_new.hh";
pub const ORIGINAL_LINES: u32 = 708;
pub const STATUS: &str = "written-partial: LinearAllocator/IndexMask ctors omitted (Vec-backed); query API covered";
pub const LEAF_SIZE_DEFAULT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest { pub index: i32, pub distance_sq: f32 }
impl Default for Nearest { fn default() -> Self { Self { index: -1, distance_sq: f32::MAX } } }

enum Node<const D: usize> {
    Leaf { start: usize, end: usize },
    Split { axis: usize, value: f32, left: Box<Node<D>>, right: Box<Node<D>> },
}
pub struct KdTree<const D: usize> {
    points: Vec<[f32; D]>,       // original order
    tree_indices: Vec<i32>,      // permuted by build
    root: Option<Node<D>>,
    bounds: Option<([f32; D], [f32; D])>,
}
fn dist_sq<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    (0..D).map(|i| (a[i] - b[i]).powi(2)).sum()
}
impl<const D: usize> KdTree<D> {
    pub fn new(points: &[[f32; D]]) -> Self { Self::with_leaf_size(points, LEAF_SIZE_DEFAULT) }
    pub fn with_leaf_size(points: &[[f32; D]], leaf_size: usize) -> Self {
        Self::from_indices(points, (0..points.len() as i32).collect(), leaf_size)
    }
    pub fn from_indices(points: &[[f32; D]], mut indices: Vec<i32>, leaf_size: usize) -> Self {
        let bounds = if indices.is_empty() { None } else {
            let (mut mn, mut mx) = (points[indices[0] as usize], points[indices[0] as usize]);
            for &i in &indices { for k in 0..D { mn[k] = mn[k].min(points[i as usize][k]); mx[k] = mx[k].max(points[i as usize][k]); } }
            Some((mn, mx))
        };
        let root = Self::build(points, &mut indices, 0, leaf_size.max(1));
        Self { points: points.to_vec(), tree_indices: indices, root, bounds }
    }
    fn build(points: &[[f32; D]], idx: &mut [i32], offset: usize, leaf: usize) -> Option<Node<D>> {
        if idx.is_empty() { return None; }
        if idx.len() <= leaf { return Some(Node::Leaf { start: offset, end: offset + idx.len() }); }
        // Split widest axis at median.
        let (mut mn, mut mx) = (points[idx[0] as usize], points[idx[0] as usize]);
        for &i in idx.iter() { for k in 0..D { mn[k] = mn[k].min(points[i as usize][k]); mx[k] = mx[k].max(points[i as usize][k]); } }
        let axis = (0..D).max_by(|&a, &b| (mx[a]-mn[a]).total_cmp(&(mx[b]-mn[b]))).unwrap_or(0);
        let mid = idx.len() / 2;
        idx.select_nth_unstable_by(mid, |&a, &b| points[a as usize][axis].total_cmp(&points[b as usize][axis]));
        let value = points[idx[mid] as usize][axis];
        let (l, r) = idx.split_at_mut(mid);
        Some(Node::Split { axis, value,
            left: Box::new(Self::build(points, l, offset, leaf).unwrap()),
            right: Box::new(Self::build(points, r, offset + mid, leaf).unwrap()) })
    }
    pub fn size(&self) -> usize { self.tree_indices.len() }
    pub fn is_empty(&self) -> bool { self.tree_indices.is_empty() }
    pub fn points(&self) -> &[[f32; D]] { &self.points }
    pub fn tree_indices(&self) -> &[i32] { &self.tree_indices }
    pub fn bounds(&self) -> Option<([f32; D], [f32; D])> { self.bounds }

    fn search(&self, node: &Node<D>, pos: &[f32; D], max_sq: f32, visit: &mut dyn FnMut(i32, f32) -> f32) {
        match node {
            Node::Leaf { start, end } => {
                let mut limit = max_sq;
                for &i in &self.tree_indices[*start..*end] {
                    let d = dist_sq(&self.points[i as usize], pos);
                    if d <= limit { limit = visit(i, d).min(limit); }
                }
            }
            Node::Split { axis, value, left, right } => {
                let diff = pos[*axis] - value;
                let (near, far) = if diff <= 0.0 { (left, right) } else { (right, left) };
                self.search(near, pos, max_sq, visit);
                if diff * diff <= max_sq { self.search(far, pos, max_sq, visit); }
            }
        }
    }
    /// Nearest index or -1; `max_distance_sq` is inclusive.
    pub fn find_nearest(&self, pos: &[f32; D], max_distance_sq: f32) -> (i32, f32) {
        self.find_nearest_filtered(pos, max_distance_sq, |_| true)
    }
    pub fn find_nearest_filtered(&self, pos: &[f32; D], max_distance_sq: f32,
                                 filter: impl Fn(i32) -> bool) -> (i32, f32) {
        let mut best = Nearest { index: -1, distance_sq: max_distance_sq };
        if let Some(root) = &self.root {
            self.search(root, pos, max_distance_sq, &mut |i, d| {
                if filter(i) && d < best.distance_sq { best = Nearest { index: i, distance_sq: d }; }
                best.distance_sq
            });
        }
        (best.index, best.distance_sq)
    }
    pub fn find_nearest_n(&self, pos: &[f32; D], n: usize, max_distance_sq: f32) -> Vec<Nearest> {
        let mut out: Vec<Nearest> = Vec::new();
        if let Some(root) = &self.root {
            self.search(root, pos, max_distance_sq, &mut |i, d| {
                let at = out.partition_point(|e| e.distance_sq <= d);
                if at < n { out.insert(at, Nearest { index: i, distance_sq: d }); out.truncate(n); }
                if out.len() >= n { out.last().map_or(max_distance_sq, |e| e.distance_sq) } else { max_distance_sq }
            });
        }
        out
    }
    pub fn foreach_in_radius(&self, pos: &[f32; D], radius: f32, mut f: impl FnMut(i32, f32)) {
        if let Some(root) = &self.root {
            self.search(root, pos, radius * radius, &mut |i, d| { f(i, d); radius * radius });
        }
    }
    pub fn find_in_radius(&self, pos: &[f32; D], radius: f32) -> Vec<Nearest> {
        let mut out = Vec::new();
        self.foreach_in_radius(pos, radius, |i, d| out.push(Nearest { index: i, distance_sq: d }));
        out.sort_by(|a, b| a.distance_sq.total_cmp(&b.distance_sq));
        out
    }
    pub fn count_in_radius(&self, pos: &[f32; D], radius: f32) -> usize {
        let mut c = 0; self.foreach_in_radius(pos, radius, |_, _| c += 1); c
    }
    /// Groups of indices at (near-)identical positions, via radius search.
    pub fn calc_duplicates(&self, epsilon: f32) -> Vec<Vec<i32>> {
        let mut seen = vec![false; self.points.len()];
        let mut groups = Vec::new();
        for &i in &self.tree_indices {
            if seen[i as usize] { continue; }
            let group: Vec<i32> = self.find_in_radius(&self.points[i as usize], epsilon)
                .iter().map(|n| n.index).collect();
            for &g in &group { seen[g as usize] = true; }
            if group.len() > 1 { groups.push(group); }
        }
        groups
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn queries() {
        let pts: Vec<[f32;2]> = (0..100).map(|i| [(i % 10) as f32, (i / 10) as f32]).collect();
        let tree = KdTree::with_leaf_size(&pts, 4);
        assert_eq!(tree.size(), 100);
        let (idx, d) = tree.find_nearest(&[3.1, 4.2], f32::MAX);
        assert_eq!(idx, 43); assert!(d < 0.1);
        assert_eq!(tree.count_in_radius(&[0.0, 0.0], 1.0), 3);
        assert_eq!(tree.find_nearest_n(&[0.0, 0.0], 3, f32::MAX).len(), 3);
        let (f, _) = tree.find_nearest_filtered(&[0.0, 0.0], f32::MAX, |i| i != 0);
        assert!(f == 1 || f == 10);
        assert!(KdTree::<3>::new(&[]).is_empty());
    }
}
