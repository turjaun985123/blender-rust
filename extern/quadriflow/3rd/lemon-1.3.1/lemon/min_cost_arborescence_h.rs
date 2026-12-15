//! MinCostArborescence: minimum cost arborescence (Edmonds' algorithm).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/min_cost_arborescence.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: the upstream Digraph + CostMap + traits
//! template parameters become a node count and an arc list with costs;
//! arcs and nodes are identified by index. The prepare/contract/
//! finalize structure and the dual variables follow upstream.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/min_cost_arborescence.h";
pub const ORIGINAL_LINES: u32 = 808;
pub const STATUS: &str = "written";

#[derive(Clone, Copy)]
struct CostArc {
    arc: usize,
    value: i64,
}

struct StackLevel {
    arcs: Vec<CostArc>,
    node_level: usize,
}

struct DualVariable {
    begin: usize,
    end: usize,
    value: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HeapState {
    Pre,
    In,
    Post,
}

/// Minimum cost arborescence rooted at a source: a minimum cost set
/// of arcs reaching every node reachable from the source, with
/// exactly one incoming arc per reached non-source node.
pub struct MinCostArborescence {
    n: usize,
    arcs: Vec<(usize, usize)>,
    cost: Vec<i64>,
    in_arcs: Vec<Vec<usize>>,
    out_arcs: Vec<Vec<usize>>,
    pred: Vec<Option<usize>>,
    arborescence: Vec<bool>,
    arc_order: Vec<i64>,
    /// -3 unreached, -2 queued, -1 processed, >= 0 dual-list index.
    node_order: Vec<i64>,
    cost_arcs: Vec<Option<CostArc>>,
    level_stack: Vec<StackLevel>,
    queue: Vec<usize>,
    dual_node_list: Vec<usize>,
    dual_variables: Vec<DualVariable>,
    heap_state: Vec<HeapState>,
    heap_prio: Vec<i64>,
}

impl MinCostArborescence {
    /// `arcs` are `(source, target, cost)` triples; arc ids are their
    /// positions in the slice.
    pub fn new(node_count: usize, arcs: &[(usize, usize, i64)]) -> Self {
        let mut in_arcs = vec![Vec::new(); node_count];
        let mut out_arcs = vec![Vec::new(); node_count];
        let mut pairs = Vec::with_capacity(arcs.len());
        let mut cost = Vec::with_capacity(arcs.len());
        for (id, &(s, t, c)) in arcs.iter().enumerate() {
            assert!(s < node_count && t < node_count);
            pairs.push((s, t));
            cost.push(c);
            out_arcs[s].push(id);
            in_arcs[t].push(id);
        }
        MinCostArborescence {
            n: node_count,
            arcs: pairs,
            cost,
            in_arcs,
            out_arcs,
            pred: vec![None; node_count],
            arborescence: vec![false; arcs.len()],
            arc_order: vec![-1; arcs.len()],
            node_order: vec![-3; node_count],
            cost_arcs: vec![None; node_count],
            level_stack: Vec::new(),
            queue: Vec::new(),
            dual_node_list: Vec::new(),
            dual_variables: Vec::new(),
            heap_state: vec![HeapState::Pre; node_count],
            heap_prio: vec![0; node_count],
        }
    }

    fn source(&self, arc: usize) -> usize {
        self.arcs[arc].0
    }

    fn target(&self, arc: usize) -> usize {
        self.arcs[arc].1
    }

    /// Cheapest candidate per source node, collected in `nodes`.
    fn offer(&mut self, nodes: &mut Vec<usize>, arc: usize, value: i64) {
        let source = self.source(arc);
        match self.cost_arcs[source] {
            None => {
                self.cost_arcs[source] = Some(CostArc { arc, value });
                nodes.push(source);
            }
            Some(cur) if cur.value > value => {
                self.cost_arcs[source] = Some(CostArc { arc, value });
            }
            _ => {}
        }
    }

    /// Record a dual variable for the cheapest candidate and push a
    /// stack level holding the reduced costs; returns the cheapest arc.
    fn settle(&mut self, nodes: &[usize], begin: usize, node_level: usize) -> usize {
        let minimum = nodes
            .iter()
            .map(|&s| self.cost_arcs[s].expect("candidate"))
            .min_by_key(|ca| ca.value)
            .expect("at least one candidate arc");
        self.arc_order[minimum.arc] = self.dual_variables.len() as i64;
        self.dual_variables.push(DualVariable {
            begin,
            end: self.dual_node_list.len(),
            value: minimum.value,
        });
        let mut level = StackLevel {
            arcs: Vec::new(),
            node_level,
        };
        for &s in nodes {
            let mut ca = self.cost_arcs[s].take().expect("candidate");
            ca.value -= minimum.value;
            level.arcs.push(ca);
        }
        self.level_stack.push(level);
        minimum.arc
    }

    fn prepare(&mut self, node: usize) -> usize {
        let level = self.dual_node_list.len();
        self.node_order[node] = level as i64;
        self.dual_node_list.push(node);
        let mut nodes = Vec::new();
        for i in 0..self.in_arcs[node].len() {
            let arc = self.in_arcs[node][i];
            let source = self.source(arc);
            if source == node || self.node_order[source] == -3 {
                continue;
            }
            let value = self.cost[arc];
            self.offer(&mut nodes, arc, value);
        }
        self.settle(&nodes, level, level)
    }

    fn bottom(&self, node: usize) -> usize {
        let mut k = self.level_stack.len() - 1;
        while (self.level_stack[k].node_level as i64) > self.node_order[node] {
            k -= 1;
        }
        self.level_stack[k].node_level
    }

    fn contract(&mut self, node: usize) -> usize {
        let node_bottom = self.bottom(node);
        let mut nodes = Vec::new();
        while self
            .level_stack
            .last()
            .map_or(false, |l| l.node_level >= node_bottom)
        {
            let level = self.level_stack.pop().unwrap();
            for ca in level.arcs {
                let source = self.source(ca.arc);
                if self.node_order[source] >= node_bottom as i64 {
                    continue;
                }
                self.offer(&mut nodes, ca.arc, ca.value);
            }
        }
        self.settle(&nodes, node_bottom, node_bottom)
    }

    fn finalize(&mut self, arc: usize) {
        let node = self.target(arc);
        self.heap_state[node] = HeapState::In;
        self.heap_prio[node] = self.arc_order[arc];
        self.pred[node] = Some(arc);
        loop {
            // Pop the in-heap node of minimum priority (upstream BinHeap).
            let mut best: Option<usize> = None;
            for v in 0..self.n {
                if self.heap_state[v] == HeapState::In
                    && best.map_or(true, |b| self.heap_prio[v] < self.heap_prio[b])
                {
                    best = Some(v);
                }
            }
            let Some(source) = best else { break };
            self.heap_state[source] = HeapState::Post;
            self.node_order[source] = -1;
            for i in 0..self.out_arcs[source].len() {
                let arc = self.out_arcs[source][i];
                if self.arc_order[arc] < 0 {
                    continue;
                }
                let target = self.target(arc);
                match self.heap_state[target] {
                    HeapState::Pre => {
                        self.heap_state[target] = HeapState::In;
                        self.heap_prio[target] = self.arc_order[arc];
                        self.pred[target] = Some(arc);
                    }
                    HeapState::In => {
                        if self.arc_order[arc] < self.heap_prio[target] {
                            self.heap_prio[target] = self.arc_order[arc];
                            self.pred[target] = Some(arc);
                        }
                    }
                    HeapState::Post => {}
                }
            }
            let pred_arc = self.pred[source].expect("finalized node has pred");
            self.arborescence[pred_arc] = true;
        }
    }

    /// Initializes the internal data structures.
    pub fn init(&mut self) {
        self.pred = vec![None; self.n];
        self.arborescence = vec![false; self.arcs.len()];
        self.arc_order = vec![-1; self.arcs.len()];
        self.node_order = vec![-3; self.n];
        self.cost_arcs = vec![None; self.n];
        self.level_stack.clear();
        self.queue.clear();
        self.dual_node_list.clear();
        self.dual_variables.clear();
        self.heap_state = vec![HeapState::Pre; self.n];
        self.heap_prio = vec![0; self.n];
    }

    /// Adds a source node: every node reachable from it is queued for
    /// processing, the source itself is marked processed.
    pub fn add_source(&mut self, source: usize) {
        let mut nodes = vec![source];
        while let Some(node) = nodes.pop() {
            for i in 0..self.out_arcs[node].len() {
                let target = self.target(self.out_arcs[node][i]);
                if self.node_order[target] == -3 {
                    self.node_order[target] = -2;
                    nodes.push(target);
                    self.queue.push(target);
                }
            }
        }
        self.node_order[source] = -1;
    }

    /// Processes the next queued node and returns it.
    pub fn process_next_node(&mut self) -> Option<usize> {
        let node = self.queue.pop()?;
        if self.node_order[node] == -2 {
            let mut arc = self.prepare(node);
            let mut source = self.source(arc);
            while self.node_order[source] != -1 {
                if self.node_order[source] >= 0 {
                    arc = self.contract(source);
                } else {
                    arc = self.prepare(source);
                }
                source = self.source(arc);
            }
            self.finalize(arc);
            self.level_stack.clear();
        }
        Some(node)
    }

    pub fn queue_size(&self) -> usize {
        self.queue.len()
    }

    pub fn empty_queue(&self) -> bool {
        self.queue.is_empty()
    }

    /// Executes the algorithm; `init` + `add_source` must come first.
    pub fn start(&mut self) {
        while self.process_next_node().is_some() {}
    }

    /// Runs the algorithm from source `s`.
    pub fn run(&mut self, s: usize) {
        self.init();
        self.add_source(s);
        self.start();
    }

    /// Total cost of the arborescence arcs.
    pub fn arborescence_cost(&self) -> i64 {
        self.arcs
            .iter()
            .enumerate()
            .filter(|(id, _)| self.arborescence(*id))
            .map(|(id, _)| self.cost[id])
            .sum()
    }

    /// Whether `arc` belongs to the arborescence (it is the
    /// predecessor arc of its target).
    pub fn arborescence(&self, arc: usize) -> bool {
        self.pred[self.target(arc)] == Some(arc)
    }

    pub fn arborescence_map(&self) -> &[bool] {
        &self.arborescence
    }

    /// The predecessor arc of `node`, or `None` for the source and
    /// unreached nodes.
    pub fn pred(&self, node: usize) -> Option<usize> {
        self.pred[node]
    }

    pub fn pred_map(&self) -> &[Option<usize>] {
        &self.pred
    }

    pub fn reached(&self, node: usize) -> bool {
        self.node_order[node] != -3
    }

    pub fn processed(&self, node: usize) -> bool {
        self.node_order[node] == -1
    }

    /// Number of dual variables.
    pub fn dual_num(&self) -> usize {
        self.dual_variables.len()
    }

    /// Sum of all dual variable values (equals the optimum cost when
    /// every node is reached).
    pub fn dual_value(&self) -> i64 {
        self.dual_variables.iter().map(|d| d.value).sum()
    }

    /// Size of the node set of dual variable `k`.
    pub fn dual_size(&self, k: usize) -> usize {
        self.dual_variables[k].end - self.dual_variables[k].begin
    }

    /// Value of dual variable `k`.
    pub fn dual_value_at(&self, k: usize) -> i64 {
        self.dual_variables[k].value
    }

    /// Nodes of dual variable `k` (upstream `DualIt`).
    pub fn dual_nodes(&self, k: usize) -> &[usize] {
        let d = &self.dual_variables[k];
        &self.dual_node_list[d.begin..d.end]
    }
}

/// Convenience function (upstream `minCostArborescence`): runs the
/// algorithm from `source`, writes the arborescence arc flags into
/// `arborescence`, and returns the total cost.
pub fn min_cost_arborescence(
    node_count: usize,
    arcs: &[(usize, usize, i64)],
    source: usize,
    arborescence: &mut [bool],
) -> i64 {
    let mut mca = MinCostArborescence::new(node_count, arcs);
    mca.run(source);
    arborescence.copy_from_slice(mca.arborescence_map());
    mca.arborescence_cost()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_tree() {
        // 0->1 (1), 0->2 (5), 1->2 (1), 2->1 (1): optimum 0-1, 1-2 = 2.
        let arcs = [(0, 1, 1), (0, 2, 5), (1, 2, 1), (2, 1, 1)];
        let mut m = MinCostArborescence::new(3, &arcs);
        m.run(0);
        assert_eq!(m.arborescence_cost(), 2);
        assert_eq!(m.pred(1), Some(0));
        assert_eq!(m.pred(2), Some(2));
        assert_eq!(m.pred(0), None);
        assert!(m.processed(2));
    }

    #[test]
    fn cycle_must_be_broken() {
        // Cheap 1<->2 cycle, expensive entry from root: optimum 11.
        let arcs = [(0, 1, 10), (0, 2, 10), (1, 2, 1), (2, 1, 1)];
        let mut flags = [false; 4];
        let cost = min_cost_arborescence(3, &arcs, 0, &mut flags);
        assert_eq!(cost, 11);
        assert_eq!(flags.iter().filter(|&&f| f).count(), 2);
    }

    #[test]
    fn three_cycle() {
        // 0->{1,2,3} cost 5 each; 1->2, 2->3, 3->1 cost 1: optimum 7.
        let arcs = [
            (0, 1, 5),
            (0, 2, 5),
            (0, 3, 5),
            (1, 2, 1),
            (2, 3, 1),
            (3, 1, 1),
        ];
        let mut m = MinCostArborescence::new(4, &arcs);
        m.run(0);
        assert_eq!(m.arborescence_cost(), 7);
        assert_eq!(m.dual_value(), 7);
        assert!(m.dual_num() >= 3);
        for k in 0..m.dual_num() {
            assert_eq!(m.dual_size(k), m.dual_nodes(k).len());
            let _ = m.dual_value_at(k);
        }
    }

    #[test]
    fn unreachable_node() {
        let arcs = [(0, 1, 3)];
        let mut m = MinCostArborescence::new(3, &arcs);
        m.init();
        m.add_source(0);
        assert_eq!(m.queue_size(), 1);
        assert!(!m.empty_queue());
        m.start();
        assert!(m.reached(1));
        assert!(!m.reached(2));
        assert_eq!(m.pred(2), None);
        assert_eq!(m.arborescence_cost(), 3);
    }
}
