//! Iterators over the directed view edges incident to a view vertex, and
//! over the feature edges / vertices along a view edge. Index-based: the
//! underlying containers are borrowed slices of directed-edge records.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMapIterators.h";
pub const ORIGINAL_LINES: u32 = 565;
pub const STATUS: &str = "written-partial: const/non-const trait variants collapsed into one iterator type";
pub const T_VERTEX: u16 = 1 << 3;
pub const NON_T_VERTEX: u16 = 1 << 2;
/// (view-edge index, incoming?) pair.
pub type DirectedViewEdge = (usize, bool);

/// Walks directed edges of either a T-vertex (sorted pointer list) or a
/// non-T vertex (plain list); both reduce to a slice + cursor here.
#[derive(Clone, Debug, PartialEq)]
pub struct OrientedViewEdgeIterator {
    pub nature: u16,
    pub edges: Vec<DirectedViewEdge>,
    pub index: usize,
}
impl OrientedViewEdgeIterator {
    pub fn new(nature: u16) -> Self { Self { nature, edges: Vec::new(), index: 0 } }
    pub fn from_t_vertex(edges: Vec<DirectedViewEdge>, index: usize) -> Self {
        Self { nature: T_VERTEX, edges, index }
    }
    pub fn from_non_t_vertex(edges: Vec<DirectedViewEdge>, index: usize) -> Self {
        Self { nature: NON_T_VERTEX, edges, index }
    }
    pub fn is_t_vertex(&self) -> bool { self.nature & T_VERTEX != 0 }
    pub fn is_begin(&self) -> bool { self.index == 0 }
    pub fn is_end(&self) -> bool { self.index >= self.edges.len() }
    pub fn increment(&mut self) -> i32 {
        if self.is_end() { return 0; }
        self.index += 1; 1
    }
    pub fn current(&self) -> Option<DirectedViewEdge> { self.edges.get(self.index).copied() }
    /// Position of `edge` in the walk, or end if absent.
    pub fn seek(&mut self, edge: usize) {
        self.index = self.edges.iter().position(|&(e, _)| e == edge)
            .unwrap_or(self.edges.len());
    }
}
impl Iterator for OrientedViewEdgeIterator {
    type Item = DirectedViewEdge;
    fn next(&mut self) -> Option<Self::Item> {
        let cur = self.current()?;
        self.index += 1;
        Some(cur)
    }
}

/// Walks a view edge's feature-edge chain in either direction.
#[derive(Clone, Debug, PartialEq)]
pub struct FEdgeIterator {
    pub chain: Vec<usize>, pub index: usize, pub reversed: bool,
}
impl FEdgeIterator {
    pub fn begin(chain: Vec<usize>) -> Self { Self { chain, index: 0, reversed: false } }
    pub fn last(chain: Vec<usize>) -> Self {
        let index = chain.len().saturating_sub(1);
        Self { chain, index, reversed: true }
    }
    pub fn is_end(&self) -> bool {
        if self.reversed { self.chain.is_empty() || self.index == usize::MAX }
        else { self.index >= self.chain.len() }
    }
    pub fn current(&self) -> Option<usize> {
        if self.is_end() { None } else { self.chain.get(self.index).copied() }
    }
    pub fn increment(&mut self) {
        if self.reversed {
            self.index = if self.index == 0 { usize::MAX } else { self.index - 1 };
        } else { self.index += 1; }
    }
}
impl Iterator for FEdgeIterator {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        let cur = self.current()?;
        self.increment();
        Some(cur)
    }
}

/// Walks the vertices along a view edge (chain endpoints in order).
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdgeVertexIterator { pub vertices: Vec<usize>, pub index: usize }
impl ViewEdgeVertexIterator {
    pub fn begin(vertices: Vec<usize>) -> Self { Self { vertices, index: 0 } }
    pub fn last(vertices: Vec<usize>) -> Self {
        let index = vertices.len().saturating_sub(1);
        Self { vertices, index }
    }
    pub fn is_end(&self) -> bool { self.index >= self.vertices.len() }
}
impl Iterator for ViewEdgeVertexIterator {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        let v = self.vertices.get(self.index).copied()?;
        self.index += 1;
        Some(v)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oriented_iterator_walk() {
        let mut it = OrientedViewEdgeIterator::from_t_vertex(vec![(1, true), (2, false)], 0);
        assert!(it.is_t_vertex() && it.is_begin() && !it.is_end());
        assert_eq!(it.next(), Some((1, true)));
        assert_eq!(it.current(), Some((2, false)));
        it.seek(9);
        assert!(it.is_end());
        assert_eq!(it.increment(), 0);
    }
    #[test]
    fn fedge_iterator_both_directions() {
        assert_eq!(FEdgeIterator::begin(vec![5, 6, 7]).collect::<Vec<_>>(), vec![5, 6, 7]);
        assert_eq!(FEdgeIterator::last(vec![5, 6, 7]).collect::<Vec<_>>(), vec![7, 6, 5]);
        assert_eq!(ViewEdgeVertexIterator::begin(vec![1, 2]).collect::<Vec<_>>(), vec![1, 2]);
    }
}
