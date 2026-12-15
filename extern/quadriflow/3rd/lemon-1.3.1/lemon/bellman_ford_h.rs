//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bellman_ford.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Bellman-Ford shortest paths over plain index inputs, with the
//! original's round-based relaxation (active-node queue), negative
//! cycle detection, limited/checked starts and path reconstruction.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bellman_ford.h";
pub const ORIGINAL_LINES: u32 = 1116;
pub const STATUS: &str = "written-partial: operation/traits/wizard template machinery replaced by f64 lengths and builder flags; digraph template replaced by plain arc list";
/// Operation traits defaults: zero / infinity / plus / less.
pub mod operation {
    pub fn zero() -> f64 { 0.0 }
    pub fn infinity() -> f64 { f64::INFINITY }
    pub fn plus(a: f64, b: f64) -> f64 { a + b }
    pub fn less(a: f64, b: f64) -> bool { a < b }
}
#[derive(Debug, Clone)]
pub struct BellmanFord {
    node_count: usize,
    arcs: Vec<(usize, usize)>,
    length: Vec<f64>,
    out_arcs: Vec<Vec<usize>>,
    pred_arc: Vec<Option<usize>>,
    dist: Vec<f64>,
    active: Vec<usize>,
    in_active: Vec<bool>,
    round: usize,
}
impl BellmanFord {
    pub fn new(node_count: usize, arcs: Vec<(usize, usize)>, length: Vec<f64>) -> Self {
        assert_eq!(arcs.len(), length.len());
        let mut out_arcs = vec![Vec::new(); node_count];
        for (i, &(u, _)) in arcs.iter().enumerate() {
            if u < node_count { out_arcs[u].push(i); }
        }
        Self { node_count, arcs, length, out_arcs,
               pred_arc: vec![None; node_count],
               dist: vec![operation::infinity(); node_count],
               active: Vec::new(), in_active: vec![false; node_count], round: 0 }
    }
    pub fn init(&mut self) {
        self.pred_arc.iter_mut().for_each(|p| *p = None);
        self.dist.iter_mut().for_each(|d| *d = operation::infinity());
        self.active.clear();
        self.in_active.iter_mut().for_each(|a| *a = false);
        self.round = 0;
    }
    pub fn add_source(&mut self, node: usize) {
        self.add_source_with_dist(node, operation::zero());
    }
    pub fn add_source_with_dist(&mut self, node: usize, dist: f64) {
        if operation::less(dist, self.dist[node]) {
            self.dist[node] = dist;
            self.pred_arc[node] = None;
        }
        if !self.in_active[node] {
            self.in_active[node] = true;
            self.active.push(node);
        }
    }
    /// One relaxation round over the active set; false when stable.
    /// `weak` rounds do not count towards the negative-cycle bound in
    /// the original; both share this body here.
    pub fn process_next_round(&mut self) -> bool {
        if self.active.is_empty() { return false; }
        self.round += 1;
        let current = std::mem::take(&mut self.active);
        for &u in &current { self.in_active[u] = false; }
        let mut changed = false;
        for u in current {
            for i in 0..self.out_arcs[u].len() {
                let arc = self.out_arcs[u][i];
                let v = self.arcs[arc].1;
                if v >= self.node_count { continue; }
                let nd = operation::plus(self.dist[u], self.length[arc]);
                if operation::less(nd, self.dist[v]) {
                    self.dist[v] = nd;
                    self.pred_arc[v] = Some(arc);
                    changed = true;
                    if !self.in_active[v] {
                        self.in_active[v] = true;
                        self.active.push(v);
                    }
                }
            }
        }
        changed
    }
    pub fn process_next_weak_round(&mut self) -> bool { self.process_next_round() }
    /// Run to stability; returns false if a negative cycle is reachable
    /// (still improving after node_count rounds).
    pub fn start(&mut self) -> bool {
        while self.process_next_round() {
            if self.round > self.node_count { return false; }
        }
        true
    }
    /// At most `limit` rounds; true iff it finished within the limit.
    pub fn limited_start(&mut self, limit: usize) -> bool {
        for _ in 0..limit {
            if !self.process_next_round() { return true; }
        }
        self.active.is_empty()
    }
    /// Start, but first verify no negative cycle via a bounded run.
    pub fn checked_start(&mut self) -> bool {
        if !self.limited_start(self.node_count) {
            // One more improving round proves a negative cycle.
            if self.process_next_round() { return false; }
        }
        self.start()
    }
    /// init + add_source + start; false on negative cycle.
    pub fn run(&mut self, source: usize) -> bool {
        self.init();
        self.add_source(source);
        self.start()
    }
    pub fn reached(&self, node: usize) -> bool { self.dist[node].is_finite() }
    pub fn dist(&self, node: usize) -> f64 { self.dist[node] }
    pub fn pred_arc(&self, node: usize) -> Option<usize> { self.pred_arc[node] }
    pub fn pred_node(&self, node: usize) -> Option<usize> {
        self.pred_arc[node].map(|a| self.arcs[a].0)
    }
    pub fn pred_map(&self) -> &[Option<usize>] { &self.pred_arc }
    pub fn dist_map(&self) -> &[f64] { &self.dist }
    pub fn path(&self, target: usize) -> Vec<usize> {
        let mut arcs = Vec::new();
        let mut node = target;
        let mut guard = 0;
        while let Some(arc) = self.pred_arc[node] {
            arcs.push(arc);
            node = self.arcs[arc].0;
            guard += 1;
            if guard > self.node_count { break; } // negative cycle
        }
        arcs.reverse();
        arcs
    }
    /// Nodes on a reachable negative cycle, if one exists: relax once
    /// more from the current state and walk predecessors.
    pub fn negative_cycle(&mut self) -> Option<Vec<usize>> {
        // Fresh bounded run from all-zero distances detects any cycle.
        let saved_dist = self.dist.clone();
        let saved_pred = self.pred_arc.clone();
        self.init();
        for n in 0..self.node_count { self.add_source(n); }
        let ok = self.limited_start(self.node_count);
        let result = if ok {
            None
        } else {
            // Find a node still relaxable, walk back node_count steps.
            let mut x = None;
            for (arc, &(u, v)) in self.arcs.iter().enumerate() {
                if self.dist[u] + self.length[arc] < self.dist[v] {
                    self.pred_arc[v] = Some(arc);
                    x = Some(v);
                    break;
                }
            }
            x.map(|mut node| {
                for _ in 0..self.node_count {
                    node = self.pred_node(node).unwrap_or(node);
                }
                let start = node;
                let mut cycle = vec![start];
                let mut cur = self.pred_node(start).unwrap_or(start);
                while cur != start && cycle.len() <= self.node_count {
                    cycle.push(cur);
                    cur = self.pred_node(cur).unwrap_or(start);
                }
                cycle
            })
        };
        self.dist = saved_dist;
        self.pred_arc = saved_pred;
        result
    }
    pub fn node_count(&self) -> usize { self.node_count }
}
/// Wizard-style configuration selecting returned maps.
#[derive(Debug, Clone, Copy, Default)]
pub struct BellmanFordWizard { pub want_pred: bool, pub want_dist: bool }
#[derive(Debug, Clone, Default)]
pub struct BellmanFordResult {
    pub pred_arc: Option<Vec<Option<usize>>>,
    pub dist: Option<Vec<f64>>,
    pub negative_cycle_free: bool,
}
impl BellmanFordWizard {
    pub fn new() -> Self { Self::default() }
    pub fn pred_map(mut self) -> Self { self.want_pred = true; self }
    pub fn dist_map(mut self) -> Self { self.want_dist = true; self }
    pub fn run(&self, node_count: usize, arcs: Vec<(usize, usize)>,
               length: Vec<f64>, source: usize) -> BellmanFordResult {
        let mut bf = BellmanFord::new(node_count, arcs, length);
        let ok = bf.run(source);
        BellmanFordResult {
            pred_arc: self.want_pred.then(|| bf.pred_map().to_vec()),
            dist: self.want_dist.then(|| bf.dist_map().to_vec()),
            negative_cycle_free: ok,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortest_paths_with_negative_arcs() {
        // 0->1 (5), 0->2 (2), 2->1 (-4), 1->3 (1), 2->3 (6)
        let arcs = vec![(0, 1), (0, 2), (2, 1), (1, 3), (2, 3)];
        let len = vec![5.0, 2.0, -4.0, 1.0, 6.0];
        let mut bf = BellmanFord::new(4, arcs, len);
        assert!(bf.run(0));
        assert_eq!(bf.dist_map(), &[0.0, -2.0, 2.0, -1.0]);
        assert_eq!(bf.path(3), vec![1, 2, 3]);
        assert!(bf.reached(3));
        assert_eq!(bf.negative_cycle(), None);
        // dist preserved across the negative_cycle probe
        assert_eq!(bf.dist(3), -1.0);
    }
    #[test]
    fn negative_cycle_detected() {
        let arcs = vec![(0, 1), (1, 2), (2, 1)];
        let len = vec![1.0, -2.0, 1.0];
        let mut bf = BellmanFord::new(3, arcs, len);
        assert!(!bf.run(0));
        let cycle = bf.negative_cycle().expect("cycle");
        assert!(cycle.contains(&1) && cycle.contains(&2));
        let r = BellmanFordWizard::new().dist_map()
            .run(3, vec![(0, 1), (1, 2)], vec![1.0, 1.0], 0);
        assert!(r.negative_cycle_free);
        assert_eq!(r.dist.unwrap()[2], 2.0);
    }
    #[test]
    fn limited_and_checked() {
        let mut bf = BellmanFord::new(3, vec![(0, 1), (1, 2)], vec![1.0, 1.0]);
        bf.init();
        bf.add_source(0);
        assert!(bf.checked_start());
        assert_eq!(bf.dist(2), 2.0);
    }
}
