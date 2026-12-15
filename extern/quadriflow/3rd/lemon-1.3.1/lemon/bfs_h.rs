//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bfs.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Breadth-first search over plain index inputs (node count + arc
//! list): predecessor/dist/reached/processed maps, queue stepping,
//! visitor hooks, wizard-style configuration, path reconstruction.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bfs.h";
pub const ORIGINAL_LINES: u32 = 1754;
pub const STATUS: &str = "written-partial: traits/wizard template machinery (SetPredMap etc., BfsWizard, BfsVisit constraints) replaced by builder flags and a Visitor trait; digraph template replaced by plain arc list";
use std::collections::VecDeque;
/// Visitor hooks (`BfsVisitor`): start/reach/process/examine/discover.
pub trait BfsVisitor {
    fn start(&mut self, _node: usize) {}
    fn reach(&mut self, _node: usize) {}
    fn process(&mut self, _node: usize) {}
    fn examine(&mut self, _arc: usize) {}
    fn discover(&mut self, _arc: usize) {}
}
pub struct NullVisitor;
impl BfsVisitor for NullVisitor {}

#[derive(Debug, Clone)]
pub struct Bfs {
    node_count: usize,
    arcs: Vec<(usize, usize)>,
    out_arcs: Vec<Vec<usize>>,
    pred_arc: Vec<Option<usize>>,
    dist: Vec<i32>,
    reached: Vec<bool>,
    processed: Vec<bool>,
    queue: VecDeque<usize>,
}
impl Bfs {
    pub fn new(node_count: usize, arcs: Vec<(usize, usize)>) -> Self {
        let mut out_arcs = vec![Vec::new(); node_count];
        for (i, &(u, _)) in arcs.iter().enumerate() {
            if u < node_count { out_arcs[u].push(i); }
        }
        Self { node_count, arcs, out_arcs,
               pred_arc: vec![None; node_count], dist: vec![-1; node_count],
               reached: vec![false; node_count], processed: vec![false; node_count],
               queue: VecDeque::new() }
    }
    /// Reset all maps (original `init`).
    pub fn init(&mut self) {
        self.pred_arc.iter_mut().for_each(|p| *p = None);
        self.dist.iter_mut().for_each(|d| *d = -1);
        self.reached.iter_mut().for_each(|r| *r = false);
        self.processed.iter_mut().for_each(|p| *p = false);
        self.queue.clear();
    }
    pub fn add_source(&mut self, node: usize) {
        if !self.reached[node] {
            self.reached[node] = true;
            self.dist[node] = 0;
            self.pred_arc[node] = None;
            self.queue.push_back(node);
        }
    }
    pub fn empty_queue(&self) -> bool { self.queue.is_empty() }
    pub fn queue_size(&self) -> usize { self.queue.len() }
    pub fn next_node(&self) -> Option<usize> { self.queue.front().copied() }
    /// Process one queued node; returns it, or None when done.
    pub fn process_next_node(&mut self) -> Option<usize> {
        self.process_next_node_visit(&mut NullVisitor)
    }
    pub fn process_next_node_visit<V: BfsVisitor>(&mut self, visitor: &mut V) -> Option<usize> {
        let u = self.queue.pop_front()?;
        visitor.process(u);
        self.processed[u] = true;
        for i in 0..self.out_arcs[u].len() {
            let arc = self.out_arcs[u][i];
            visitor.examine(arc);
            let v = self.arcs[arc].1;
            if v < self.node_count && !self.reached[v] {
                self.reached[v] = true;
                self.dist[v] = self.dist[u] + 1;
                self.pred_arc[v] = Some(arc);
                visitor.discover(arc);
                visitor.reach(v);
                self.queue.push_back(v);
            }
        }
        Some(u)
    }
    /// Run from the queued sources until the queue drains.
    pub fn start(&mut self) { while self.process_next_node().is_some() {} }
    pub fn start_visit<V: BfsVisitor>(&mut self, visitor: &mut V) {
        while self.process_next_node_visit(visitor).is_some() {}
    }
    /// init + add_source + start (original `run(source)`).
    pub fn run(&mut self, source: usize) {
        self.init();
        self.add_source(source);
        self.start();
    }
    pub fn run_visit<V: BfsVisitor>(&mut self, source: usize, visitor: &mut V) {
        self.init();
        visitor.start(source);
        self.add_source(source);
        visitor.reach(source);
        self.start_visit(visitor);
    }
    pub fn reached(&self, node: usize) -> bool { self.reached[node] }
    pub fn processed(&self, node: usize) -> bool { self.processed[node] }
    /// Distance in arcs, -1 when unreached.
    pub fn dist(&self, node: usize) -> i32 { self.dist[node] }
    pub fn pred_arc(&self, node: usize) -> Option<usize> { self.pred_arc[node] }
    pub fn pred_node(&self, node: usize) -> Option<usize> {
        self.pred_arc[node].map(|a| self.arcs[a].0)
    }
    pub fn pred_map(&self) -> &[Option<usize>] { &self.pred_arc }
    pub fn dist_map(&self) -> &[i32] { &self.dist }
    pub fn reached_map(&self) -> &[bool] { &self.reached }
    pub fn processed_map(&self) -> &[bool] { &self.processed }
    /// Arc-id path from a source to `target` (empty if source itself
    /// or unreached; check `reached` to distinguish).
    pub fn path(&self, target: usize) -> Vec<usize> {
        let mut arcs = Vec::new();
        let mut node = target;
        while let Some(arc) = self.pred_arc[node] {
            arcs.push(arc);
            node = self.arcs[arc].0;
        }
        arcs.reverse();
        arcs
    }
    pub fn node_count(&self) -> usize { self.node_count }
    pub fn arc_count(&self) -> usize { self.arcs.len() }
}
/// Wizard-style one-shot configuration (`bfs(graph).distMap(..)...`):
/// selects which maps the caller wants back.
#[derive(Debug, Clone, Copy, Default)]
pub struct BfsWizard {
    pub want_pred: bool,
    pub want_dist: bool,
    pub want_reached: bool,
    pub want_processed: bool,
}
#[derive(Debug, Clone, Default)]
pub struct BfsResult {
    pub pred_arc: Option<Vec<Option<usize>>>,
    pub dist: Option<Vec<i32>>,
    pub reached: Option<Vec<bool>>,
    pub processed: Option<Vec<bool>>,
}
impl BfsWizard {
    pub fn new() -> Self { Self::default() }
    pub fn pred_map(mut self) -> Self { self.want_pred = true; self }
    pub fn dist_map(mut self) -> Self { self.want_dist = true; self }
    pub fn reached_map(mut self) -> Self { self.want_reached = true; self }
    pub fn processed_map(mut self) -> Self { self.want_processed = true; self }
    pub fn run(&self, node_count: usize, arcs: Vec<(usize, usize)>, source: usize)
        -> BfsResult {
        let mut bfs = Bfs::new(node_count, arcs);
        bfs.run(source);
        BfsResult {
            pred_arc: self.want_pred.then(|| bfs.pred_map().to_vec()),
            dist: self.want_dist.then(|| bfs.dist_map().to_vec()),
            reached: self.want_reached.then(|| bfs.reached_map().to_vec()),
            processed: self.want_processed.then(|| bfs.processed_map().to_vec()),
        }
    }
}
/// Free-function form (`bfsVisit`): run with a visitor.
pub fn bfs_visit<V: BfsVisitor>(node_count: usize, arcs: Vec<(usize, usize)>,
                                source: usize, visitor: &mut V) -> Bfs {
    let mut bfs = Bfs::new(node_count, arcs);
    bfs.run_visit(source, visitor);
    bfs
}
#[cfg(test)]
mod tests {
    use super::*;
    fn graph() -> (usize, Vec<(usize, usize)>) {
        (6, vec![(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (1, 5)])
    }
    #[test]
    fn bfs_maps_and_path() {
        let (n, arcs) = graph();
        let mut bfs = Bfs::new(n, arcs);
        bfs.run(0);
        assert_eq!(bfs.dist_map(), &[0, 1, 1, 2, 3, 2]);
        assert!(bfs.reached(4) && bfs.processed(4));
        assert_eq!(bfs.path(4).len(), 3);
        assert_eq!(bfs.pred_node(4), Some(3));
        // multi-source + stepping
        bfs.init();
        bfs.add_source(1);
        bfs.add_source(2);
        assert_eq!(bfs.queue_size(), 2);
        assert_eq!(bfs.next_node(), Some(1));
        assert_eq!(bfs.process_next_node(), Some(1));
        bfs.start();
        assert_eq!(bfs.dist(4), 2);
        assert!(!bfs.reached(0) && bfs.dist(0) == -1);
        // wizard
        let (n, arcs) = graph();
        let r = BfsWizard::new().dist_map().reached_map().run(n, arcs, 0);
        assert_eq!(r.dist.unwrap()[4], 3);
        assert!(r.pred_arc.is_none());
    }
    #[test]
    fn visitor_hooks() {
        struct Count { reached: usize, examined: usize }
        impl BfsVisitor for Count {
            fn reach(&mut self, _: usize) { self.reached += 1; }
            fn examine(&mut self, _: usize) { self.examined += 1; }
        }
        let (n, arcs) = graph();
        let mut c = Count { reached: 0, examined: 0 };
        let bfs = bfs_visit(n, arcs, 0, &mut c);
        assert_eq!(c.reached, 6);
        assert_eq!(c.examined, 6);
        assert_eq!(bfs.dist(5), 2);
    }
}
