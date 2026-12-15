//! MaxCardinalitySearch: maximum cardinality search in a digraph.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/max_cardinality_search.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: the upstream Digraph + CapacityMap +
//! traits/heap template parameters become a node count, an arc list
//! with capacities, and an internal max-heap scan. The default
//! upstream capacity (constant 1 per arc) is `new_unweighted`.
//! Tie-breaking among equal cardinalities may differ from BinHeap.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/max_cardinality_search.h";
pub const ORIGINAL_LINES: u32 = 794;
pub const STATUS: &str = "written";

/// Heap state of a node, mirroring upstream `Heap::PRE_HEAP` etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    PreHeap,
    InHeap,
    PostHeap,
}

/// Maximum cardinality search. It first chooses a source node, then
/// repeatedly processes an unprocessed node of maximum cardinality,
/// where a node's cardinality is the sum of capacities on arcs from
/// it to already processed nodes (upstream walks in-arcs of the node
/// being processed and credits their sources). If the digraph has a
/// cut, `run()` restarts from any unprocessed node.
pub struct MaxCardinalitySearch {
    n: usize,
    /// In-arcs per node: (source, capacity).
    in_arcs: Vec<Vec<(usize, i64)>>,
    state: Vec<State>,
    /// Current priority while in the heap; final cardinality after.
    prio: Vec<i64>,
    cardinality: Vec<i64>,
    processed: Vec<bool>,
    order: Vec<usize>,
}

impl MaxCardinalitySearch {
    /// `arcs` are `(source, target, capacity)` triples.
    pub fn new(node_count: usize, arcs: &[(usize, usize, i64)]) -> Self {
        let mut in_arcs = vec![Vec::new(); node_count];
        for &(s, t, c) in arcs {
            assert!(s < node_count && t < node_count);
            in_arcs[t].push((s, c));
        }
        MaxCardinalitySearch {
            n: node_count,
            in_arcs,
            state: vec![State::PreHeap; node_count],
            prio: vec![0; node_count],
            cardinality: vec![0; node_count],
            processed: vec![false; node_count],
            order: Vec::new(),
        }
    }

    /// Unit capacity on every arc: upstream's default
    /// `ConstMap<Arc, Const<int, 1>>` capacity map.
    pub fn new_unweighted(node_count: usize, arcs: &[(usize, usize)]) -> Self {
        let weighted: Vec<(usize, usize, i64)> =
            arcs.iter().map(|&(s, t)| (s, t, 1)).collect();
        Self::new(node_count, &weighted)
    }

    /// Initializes the internal data structures and clears the heap.
    pub fn init(&mut self) {
        self.state = vec![State::PreHeap; self.n];
        self.prio = vec![0; self.n];
        self.cardinality = vec![0; self.n];
        self.processed = vec![false; self.n];
        self.order.clear();
    }

    /// Adds a new source node with the given initial cardinality
    /// (upstream default 0), if it has not been added yet.
    pub fn add_source(&mut self, source: usize, capacity: i64) {
        if self.state[source] == State::PreHeap {
            self.state[source] = State::InHeap;
            self.prio[source] = capacity;
        }
    }

    fn top(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        for v in 0..self.n {
            if self.state[v] == State::InHeap
                && best.map_or(true, |b| self.prio[v] > self.prio[b])
            {
                best = Some(v);
            }
        }
        best
    }

    fn finalize(&mut self, node: usize, capacity: i64) {
        self.processed[node] = true;
        self.cardinality[node] = capacity;
        self.state[node] = State::PostHeap;
        self.order.push(node);
    }

    /// Processes the next node in the priority heap and returns it, or
    /// `None` when the heap is empty (upstream requires non-empty).
    pub fn process_next_node(&mut self) -> Option<usize> {
        let node = self.top()?;
        let capacity = self.prio[node];
        self.finalize(node, capacity);
        for i in 0..self.in_arcs[node].len() {
            let (source, cap) = self.in_arcs[node][i];
            match self.state[source] {
                State::PreHeap => {
                    self.state[source] = State::InHeap;
                    self.prio[source] = cap;
                }
                State::InHeap => {
                    // Upstream heap "decrease" on a max-heap raises the
                    // priority by the arc capacity.
                    self.prio[source] += cap;
                }
                State::PostHeap => {}
            }
        }
        Some(node)
    }

    /// Next node to be processed, or `None` if the heap is empty.
    pub fn next_node(&self) -> Option<usize> {
        self.top()
    }

    pub fn empty_queue(&self) -> bool {
        self.top().is_none()
    }

    /// Number of nodes waiting in the heap (upstream `emptySize`,
    /// despite the name).
    pub fn empty_size(&self) -> usize {
        self.state.iter().filter(|&&s| s == State::InHeap).count()
    }

    /// Executes the algorithm from the added source(s).
    /// `init` and at least one `add_source` must come first.
    pub fn start(&mut self) {
        while self.process_next_node().is_some() {}
    }

    /// Executes until `dest` is reached; `dest` is finalized (marked
    /// processed with its current cardinality) but its in-neighbors
    /// are not credited, matching upstream `start(Node)`.
    pub fn start_until(&mut self, dest: usize) {
        while let Some(top) = self.top() {
            if top == dest {
                let capacity = self.prio[top];
                self.finalize(top, capacity);
                break;
            }
            self.process_next_node();
        }
    }

    /// Executes until a node satisfying `stop` tops the heap; that
    /// node is finalized as in `start_until`.
    pub fn start_until_if<F: Fn(usize) -> bool>(&mut self, stop: F) {
        while let Some(top) = self.top() {
            if stop(top) {
                let capacity = self.prio[top];
                self.finalize(top, capacity);
                break;
            }
            self.process_next_node();
        }
    }

    /// Runs the search from node `s`: init + add_source(s) + start.
    pub fn run_from(&mut self, s: usize) {
        self.init();
        self.add_source(s, 0);
        self.start();
    }

    /// Runs the search over the whole digraph, restarting from every
    /// still-unreached node.
    pub fn run(&mut self) {
        self.init();
        for v in 0..self.n {
            if !self.reached(v) {
                self.add_source(v, 0);
                self.start();
            }
        }
    }

    /// The cardinality of a node: capacity sum on arcs from it to
    /// nodes processed before it. Undefined for unreached nodes.
    pub fn cardinality(&self, node: usize) -> i64 {
        self.cardinality[node]
    }

    pub fn cardinality_map(&self) -> &[i64] {
        &self.cardinality
    }

    /// The current (still growing) cardinality of a reached but not
    /// yet processed node.
    pub fn current_cardinality(&self, node: usize) -> i64 {
        self.prio[node]
    }

    pub fn reached(&self, v: usize) -> bool {
        self.state[v] != State::PreHeap
    }

    pub fn processed(&self, v: usize) -> bool {
        self.state[v] == State::PostHeap
    }

    pub fn processed_map(&self) -> &[bool] {
        &self.processed
    }

    /// Nodes in the order they were processed (extra query; upstream
    /// observes the order via processNextNode).
    pub fn order(&self) -> &[usize] {
        &self.order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chordal_ordering() {
        // Undirected path 0-1-2-3 plus chord 1-3, both arc directions.
        let mut arcs = Vec::new();
        for (a, b) in [(0, 1), (1, 2), (2, 3), (1, 3)] {
            arcs.push((a, b));
            arcs.push((b, a));
        }
        let mut mcs = MaxCardinalitySearch::new_unweighted(4, &arcs);
        mcs.run_from(0);
        // 0 first; then 1 (card 1); then 2 and 3 both have card 1,
        // lowest id wins here; last node has card 2.
        assert_eq!(mcs.order(), &[0, 1, 2, 3]);
        assert_eq!(mcs.cardinality(0), 0);
        assert_eq!(mcs.cardinality(1), 1);
        assert_eq!(mcs.cardinality(3), 2);
        assert!(mcs.processed(3));
    }

    #[test]
    fn weighted_and_disconnected() {
        // Two components; run() must restart and reach everything.
        let arcs = [(0, 1, 5), (1, 0, 5), (2, 3, 1), (3, 2, 1)];
        let mut mcs = MaxCardinalitySearch::new(4, &arcs);
        mcs.run();
        assert_eq!(mcs.order().len(), 4);
        assert_eq!(mcs.cardinality(1), 5);
        assert_eq!(mcs.cardinality(3), 1);
    }

    #[test]
    fn manual_control() {
        let arcs = [(0, 1), (1, 0), (1, 2), (2, 1)];
        let mut mcs = MaxCardinalitySearch::new_unweighted(3, &arcs);
        mcs.init();
        mcs.add_source(0, 0);
        assert_eq!(mcs.next_node(), Some(0));
        assert_eq!(mcs.process_next_node(), Some(0));
        assert_eq!(mcs.current_cardinality(1), 1);
        assert!(!mcs.empty_queue());
        assert_eq!(mcs.empty_size(), 1);
        mcs.start_until(2);
        assert!(mcs.processed(2));
        assert_eq!(mcs.cardinality(2), 1);
    }
}
