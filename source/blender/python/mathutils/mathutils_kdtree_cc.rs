//! Rust equivalent of `mathutils_kdtree.cc` (`mathutils.kdtree.KDTree`):
//! a balanced KD-tree for 2D/3D nearest-neighbour lookups. Points are
//! inserted with caller-chosen indices, `balance()` builds the tree, then
//! `find` / `find_n` / `find_range` query it.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_kdtree.cc";
pub const ORIGINAL_LINES: u32 = 771;
pub const STATUS: &str = "written";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KdError {
    NegativeSize,
    BadDimensions(i32),
    IndexNegative,
    CapacityExceeded,
    NotBalanced,
    DimensionMismatch,
}
impl std::fmt::Display for KdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NegativeSize => write!(f, "negative 'size' given"),
            Self::BadDimensions(d) => write!(f, "dimensions must be 2 or 3, got {d}"),
            Self::IndexNegative => write!(f, "index must be non-negative"),
            Self::CapacityExceeded => write!(f, "KDTree is full"),
            Self::NotBalanced => write!(f, "KDTree must be balanced before searching"),
            Self::DimensionMismatch => write!(f, "coordinate dimension mismatch"),
        }
    }
}
impl std::error::Error for KdError {}
pub type KdResult<T> = Result<T, KdError>;

/// One query result: `(co, index, distance)`, as the Python tuples.
#[derive(Debug, Clone, PartialEq)]
pub struct Nearest {
    pub co: Vec<f32>,
    pub index: i32,
    pub distance: f32,
}

#[derive(Debug, Clone)]
struct Node {
    point: usize, // index into positions/indices
    axis: usize,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

#[derive(Debug, Clone)]
pub struct KdTree {
    positions: Vec<[f32; 3]>,
    indices: Vec<i32>,
    root: Option<Box<Node>>,
    maxsize: usize,
    count_balance: usize,
    dimensions: usize,
}

impl KdTree {
    /// `KDTree(size, dimensions=3)`; dimensions must be 2 or 3.
    pub fn new(size: i64, dimensions: i32) -> KdResult<Self> {
        if size < 0 {
            return Err(KdError::NegativeSize);
        }
        if dimensions != 2 && dimensions != 3 {
            return Err(KdError::BadDimensions(dimensions));
        }
        Ok(Self {
            positions: Vec::new(),
            indices: Vec::new(),
            root: None,
            maxsize: size as usize,
            count_balance: usize::MAX,
            dimensions: dimensions as usize,
        })
    }
    pub fn dimensions(&self) -> usize { self.dimensions }
    pub fn len(&self) -> usize { self.positions.len() }
    pub fn is_empty(&self) -> bool { self.positions.is_empty() }

    /// `insert(co, index)`; invalidates any previous balance.
    pub fn insert(&mut self, co: &[f32], index: i32) -> KdResult<()> {
        if co.len() != self.dimensions {
            return Err(KdError::DimensionMismatch);
        }
        if index < 0 {
            return Err(KdError::IndexNegative);
        }
        if self.positions.len() >= self.maxsize {
            return Err(KdError::CapacityExceeded);
        }
        let mut p = [0.0f32; 3];
        p[..co.len()].copy_from_slice(co);
        self.root = None;
        self.positions.push(p);
        self.indices.push(index);
        Ok(())
    }

    /// `balance()`: build a median-split tree over the inserted points.
    pub fn balance(&mut self) {
        let mut order: Vec<usize> = (0..self.positions.len()).collect();
        self.root = build(&self.positions, &mut order, 0, self.dimensions);
        self.count_balance = self.positions.len();
    }

    fn check_query(&self, co: &[f32]) -> KdResult<[f32; 3]> {
        if co.len() != self.dimensions {
            return Err(KdError::DimensionMismatch);
        }
        if self.count_balance != self.positions.len() {
            return Err(KdError::NotBalanced);
        }
        let mut p = [0.0f32; 3];
        p[..co.len()].copy_from_slice(co);
        Ok(p)
    }

    fn make_nearest(&self, point: usize, dist_sq: f32) -> Nearest {
        Nearest {
            co: self.positions[point][..self.dimensions].to_vec(),
            index: self.indices[point],
            distance: dist_sq.sqrt(),
        }
    }

    /// `find(co, filter=None)`: nearest point, optionally filtered by index.
    pub fn find(&self, co: &[f32], filter: Option<&dyn Fn(i32) -> bool>)
        -> KdResult<Option<Nearest>>
    {
        let q = self.check_query(co)?;
        let mut best: Option<(usize, f32)> = None;
        if let Some(root) = &self.root {
            find_nearest(root, &self.positions, &self.indices, self.dimensions, &q, filter, &mut best);
        }
        Ok(best.map(|(p, d)| self.make_nearest(p, d)))
    }

    /// `find_n(co, n)`: the `n` nearest points, sorted by distance.
    pub fn find_n(&self, co: &[f32], n: usize) -> KdResult<Vec<Nearest>> {
        let q = self.check_query(co)?;
        let mut heap: BinaryHeap<HeapEntry> = BinaryHeap::new();
        if let Some(root) = &self.root {
            find_n_rec(root, &self.positions, self.dimensions, &q, n, &mut heap);
        }
        let mut out: Vec<(usize, f32)> = heap.into_iter().map(|e| (e.point, e.dist_sq)).collect();
        out.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));
        Ok(out.into_iter().map(|(p, d)| self.make_nearest(p, d)).collect())
    }

    /// `find_range(co, radius)`: all points within `radius`, sorted.
    pub fn find_range(&self, co: &[f32], radius: f32) -> KdResult<Vec<Nearest>> {
        let q = self.check_query(co)?;
        let mut hits: Vec<(usize, f32)> = Vec::new();
        if let Some(root) = &self.root {
            find_range_rec(root, &self.positions, self.dimensions, &q, radius * radius, &mut hits);
        }
        hits.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));
        Ok(hits.into_iter().map(|(p, d)| self.make_nearest(p, d)).collect())
    }
}

fn build(positions: &[[f32; 3]], order: &mut [usize], depth: usize, dims: usize)
    -> Option<Box<Node>>
{
    if order.is_empty() {
        return None;
    }
    let axis = depth % dims;
    order.sort_by(|&a, &b| {
        positions[a][axis].partial_cmp(&positions[b][axis]).unwrap_or(Ordering::Equal)
    });
    let mid = order.len() / 2;
    let point = order[mid];
    let (left_slice, rest) = order.split_at_mut(mid);
    let right_slice = &mut rest[1..];
    Some(Box::new(Node {
        point,
        axis,
        left: build(positions, left_slice, depth + 1, dims),
        right: build(positions, right_slice, depth + 1, dims),
    }))
}

fn dist_sq(a: &[f32; 3], b: &[f32; 3], dims: usize) -> f32 {
    (0..dims).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

fn find_nearest(
    node: &Node, positions: &[[f32; 3]], indices: &[i32], dims: usize, q: &[f32; 3],
    filter: Option<&dyn Fn(i32) -> bool>, best: &mut Option<(usize, f32)>,
) {
    let d = dist_sq(&positions[node.point], q, dims);
    if filter.map_or(true, |f| f(indices[node.point]))
        && best.map_or(true, |(_, bd)| d < bd)
    {
        *best = Some((node.point, d));
    }
    let diff = q[node.axis] - positions[node.point][node.axis];
    let (near, far) = if diff < 0.0 { (&node.left, &node.right) } else { (&node.right, &node.left) };
    if let Some(child) = near {
        find_nearest(child, positions, indices, dims, q, filter, best);
    }
    if best.map_or(true, |(_, bd)| diff * diff < bd) {
        if let Some(child) = far {
            find_nearest(child, positions, indices, dims, q, filter, best);
        }
    }
}

#[derive(PartialEq)]
struct HeapEntry {
    dist_sq: f32,
    point: usize,
}
impl Eq for HeapEntry {}
impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.dist_sq.partial_cmp(&other.dist_sq).unwrap_or(Ordering::Equal)
    }
}

fn find_n_rec(
    node: &Node, positions: &[[f32; 3]], dims: usize, q: &[f32; 3], n: usize,
    heap: &mut BinaryHeap<HeapEntry>,
) {
    if n == 0 {
        return;
    }
    let d = dist_sq(&positions[node.point], q, dims);
    if heap.len() < n {
        heap.push(HeapEntry { dist_sq: d, point: node.point });
    } else if let Some(top) = heap.peek() {
        if d < top.dist_sq {
            heap.pop();
            heap.push(HeapEntry { dist_sq: d, point: node.point });
        }
    }
    let diff = q[node.axis] - positions[node.point][node.axis];
    let (near, far) = if diff < 0.0 { (&node.left, &node.right) } else { (&node.right, &node.left) };
    if let Some(child) = near {
        find_n_rec(child, positions, dims, q, n, heap);
    }
    let worst = heap.peek().map_or(f32::INFINITY, |e| e.dist_sq);
    if heap.len() < n || diff * diff < worst {
        if let Some(child) = far {
            find_n_rec(child, positions, dims, q, n, heap);
        }
    }
}

fn find_range_rec(
    node: &Node, positions: &[[f32; 3]], dims: usize, q: &[f32; 3], radius_sq: f32,
    hits: &mut Vec<(usize, f32)>,
) {
    let d = dist_sq(&positions[node.point], q, dims);
    if d <= radius_sq {
        hits.push((node.point, d));
    }
    let diff = q[node.axis] - positions[node.point][node.axis];
    let (near, far) = if diff < 0.0 { (&node.left, &node.right) } else { (&node.right, &node.left) };
    if let Some(child) = near {
        find_range_rec(child, positions, dims, q, radius_sq, hits);
    }
    if diff * diff <= radius_sq {
        if let Some(child) = far {
            find_range_rec(child, positions, dims, q, radius_sq, hits);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_kdtree() -> ModuleDef {
    ModuleDef { name: "mathutils.kdtree", methods: &["KDTree"] }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> KdTree {
        let mut kd = KdTree::new(4, 3).unwrap();
        kd.insert(&[0.0, 0.0, 0.0], 10).unwrap();
        kd.insert(&[1.0, 0.0, 0.0], 11).unwrap();
        kd.insert(&[0.0, 2.0, 0.0], 12).unwrap();
        kd.insert(&[5.0, 5.0, 5.0], 13).unwrap();
        kd.balance();
        kd
    }
    #[test]
    fn find_and_filter() {
        let kd = sample();
        let hit = kd.find(&[0.9, 0.1, 0.0], None).unwrap().unwrap();
        assert_eq!(hit.index, 11);
        let hit = kd.find(&[0.9, 0.1, 0.0], Some(&|i| i != 11)).unwrap().unwrap();
        assert_eq!(hit.index, 10);
    }
    #[test]
    fn find_n_and_range() {
        let kd = sample();
        let n = kd.find_n(&[0.0, 0.0, 0.0], 2).unwrap();
        assert_eq!(n.iter().map(|h| h.index).collect::<Vec<_>>(), vec![10, 11]);
        let r = kd.find_range(&[0.0, 0.0, 0.0], 2.0).unwrap();
        assert_eq!(r.len(), 3);
    }
    #[test]
    fn errors() {
        assert!(KdTree::new(-1, 3).is_err());
        assert!(KdTree::new(1, 4).is_err());
        let mut kd = KdTree::new(1, 2).unwrap();
        kd.insert(&[0.0, 0.0], 0).unwrap();
        assert!(kd.find(&[0.0, 0.0], None).is_err()); // not balanced
        assert!(kd.insert(&[1.0, 1.0], 1).is_err()); // full
    }
}
