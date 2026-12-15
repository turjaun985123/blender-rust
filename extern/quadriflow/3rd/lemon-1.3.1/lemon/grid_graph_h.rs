//! Rectangular grid graph: nodes are lattice points, edges join orthogonal neighbours, ids computed from coordinates.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `grid_graph.h`. Self-contained: node/edge handles are
//! plain indices instead of LEMON's template extender/notifier/maps.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/grid_graph.h";
pub const ORIGINAL_LINES: u32 = 699;
pub const STATUS: &str = "written-partial: GraphExtender notifiers, item maps and iterator invalidation semantics";


#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Node(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Edge(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Arc(pub usize);

/// `width` columns by `height` rows. Node id = `row*width + col`.
/// Horizontal edges come first (`height*(width-1)` of them, row-major),
/// then vertical edges (`(height-1)*width`, row-major). Arc `2*e` runs
/// u->v (rightward/downward), `2*e+1` the reverse.
#[derive(Clone, Debug, Default)]
pub struct GridGraph { width: usize, height: usize }
impl GridGraph {
    pub fn new(width: usize, height: usize) -> Self { Self { width, height } }
    pub fn resize(&mut self, width: usize, height: usize) { self.width = width; self.height = height; }
    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }
    pub fn node_num(&self) -> usize { self.width * self.height }
    fn horiz_num(&self) -> usize { self.height * self.width.saturating_sub(1) }
    pub fn edge_num(&self) -> usize {
        self.horiz_num() + self.height.saturating_sub(1) * self.width
    }
    pub fn arc_num(&self) -> usize { 2 * self.edge_num() }
    pub fn max_node_id(&self) -> i64 { self.node_num() as i64 - 1 }
    pub fn max_edge_id(&self) -> i64 { self.edge_num() as i64 - 1 }
    pub fn max_arc_id(&self) -> i64 { self.arc_num() as i64 - 1 }
    pub fn valid(&self, v: Node) -> bool { v.0 < self.node_num() }
    pub fn node(&self, col: usize, row: usize) -> Option<Node> {
        (col < self.width && row < self.height).then_some(Node(row * self.width + col))
    }
    pub fn col(&self, v: Node) -> usize { if self.width == 0 { 0 } else { v.0 % self.width } }
    pub fn row(&self, v: Node) -> usize { if self.width == 0 { 0 } else { v.0 / self.width } }
    /// (col, row) coordinates; LEMON's `IndexMap`.
    pub fn pos(&self, v: Node) -> (usize, usize) { (self.col(v), self.row(v)) }
    pub fn node_from_id(&self, id: usize) -> Option<Node> { (id < self.node_num()).then_some(Node(id)) }
    pub fn edge_from_id(&self, id: usize) -> Option<Edge> { (id < self.edge_num()).then_some(Edge(id)) }
    pub fn arc_from_id(&self, id: usize) -> Option<Arc> { (id < self.arc_num()).then_some(Arc(id)) }
    pub fn right(&self, v: Node) -> Option<Node> { self.node(self.col(v) + 1, self.row(v)) }
    pub fn left(&self, v: Node) -> Option<Node> { self.col(v).checked_sub(1).and_then(|c| self.node(c, self.row(v))) }
    pub fn up(&self, v: Node) -> Option<Node> { self.row(v).checked_sub(1).and_then(|r| self.node(self.col(v), r)) }
    pub fn down(&self, v: Node) -> Option<Node> { self.node(self.col(v), self.row(v) + 1) }
    pub fn edge(&self, a: Node, b: Node) -> Option<Edge> {
        if !self.valid(a) || !self.valid(b) { return None; }
        let (ca, ra, cb, rb) = (self.col(a), self.row(a), self.col(b), self.row(b));
        if ra == rb && ca.abs_diff(cb) == 1 {
            Some(Edge(ra * (self.width - 1) + ca.min(cb)))
        } else if ca == cb && ra.abs_diff(rb) == 1 {
            Some(Edge(self.horiz_num() + ra.min(rb) * self.width + ca))
        } else { None }
    }
    pub fn find_edge(&self, a: Node, b: Node) -> Option<Edge> { self.edge(a, b) }
    pub fn u(&self, e: Edge) -> Node { Node(self.endpoints(e).0) }
    pub fn v(&self, e: Edge) -> Node { Node(self.endpoints(e).1) }
    fn endpoints(&self, e: Edge) -> (usize, usize) {
        if e.0 < self.horiz_num() {
            let per = self.width - 1;
            let (r, c) = (e.0 / per, e.0 % per);
            (r * self.width + c, r * self.width + c + 1)
        } else {
            let k = e.0 - self.horiz_num();
            let (r, c) = (k / self.width.max(1), k % self.width.max(1));
            (r * self.width + c, (r + 1) * self.width + c)
        }
    }
    pub fn direct(&self, e: Edge, forward: bool) -> Arc { Arc(2 * e.0 + usize::from(!forward)) }
    pub fn direction(&self, a: Arc) -> bool { a.0 % 2 == 0 }
    pub fn source(&self, a: Arc) -> Node {
        if self.direction(a) { self.u(Edge(a.0 / 2)) } else { self.v(Edge(a.0 / 2)) }
    }
    pub fn target(&self, a: Arc) -> Node {
        if self.direction(a) { self.v(Edge(a.0 / 2)) } else { self.u(Edge(a.0 / 2)) }
    }
    pub fn find_arc(&self, a: Node, b: Node) -> Option<Arc> {
        self.edge(a, b).map(|e| self.direct(e, self.u(e) == a))
    }
    pub fn nodes(&self) -> Vec<Node> { (0..self.node_num()).map(Node).collect() }
    pub fn edges(&self) -> Vec<Edge> { (0..self.edge_num()).map(Edge).collect() }
    pub fn arcs(&self) -> Vec<Arc> { (0..self.arc_num()).map(Arc).collect() }
    pub fn neighbours(&self, v: Node) -> Vec<Node> {
        [self.right(v), self.down(v), self.left(v), self.up(v)].into_iter().flatten().collect()
    }
    pub fn inc_edges(&self, v: Node) -> Vec<Edge> {
        self.neighbours(v).into_iter().filter_map(|w| self.edge(v, w)).collect()
    }
    pub fn out_arcs(&self, v: Node) -> Vec<Arc> {
        self.neighbours(v).into_iter().filter_map(|w| self.find_arc(v, w)).collect()
    }
    pub fn in_arcs(&self, v: Node) -> Vec<Arc> {
        self.neighbours(v).into_iter().filter_map(|w| self.find_arc(w, v)).collect()
    }
    /// Column of every node, in id order (LEMON `ColMap`).
    pub fn col_map(&self) -> Vec<usize> { self.nodes().iter().map(|&v| self.col(v)).collect() }
    /// Row of every node, in id order (LEMON `RowMap`).
    pub fn row_map(&self) -> Vec<usize> { self.nodes().iter().map(|&v| self.row(v)).collect() }
    /// (col,row) of every node, in id order (LEMON `IndexMap`).
    pub fn index_map(&self) -> Vec<(usize, usize)> { self.nodes().iter().map(|&v| self.pos(v)).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_degrees() {
        let g = GridGraph::new(4, 3);
        assert_eq!(g.node_num(), 12);
        assert_eq!(g.edge_num(), 3 * 3 + 2 * 4);
        assert_eq!(g.neighbours(g.node(0, 0).unwrap()).len(), 2);
        assert_eq!(g.neighbours(g.node(1, 1).unwrap()).len(), 4);
    }
    #[test]
    fn edge_ids_bijective() {
        let g = GridGraph::new(5, 4);
        for e in g.edges() { assert_eq!(g.edge(g.u(e), g.v(e)), Some(e)); }
        assert_eq!(g.edge(g.node(0, 0).unwrap(), g.node(1, 1).unwrap()), None);
        let a = g.find_arc(g.node(2, 1).unwrap(), g.node(1, 1).unwrap()).unwrap();
        assert_eq!(g.target(a), g.node(1, 1).unwrap());
    }
}
