//! NagamochiIbaraki: minimum cut in an undirected graph.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/nagamochi_ibaraki.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: the upstream Graph + CapacityMap + traits
//! template parameters become a node count and an edge list with
//! capacities (parallel edges are summed, self-loops ignored, as
//! upstream). Contracted supernodes are kept as member lists with a
//! weight table between them instead of upstream's intrusive arc
//! lists; the phase structure (maximum adjacency ordering, prefix cut
//! values, contraction of edges whose cut value reaches the phase
//! minimum) follows upstream.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/nagamochi_ibaraki.h";
pub const ORIGINAL_LINES: u32 = 702;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// A contracted set of original nodes.
struct Component {
    members: Vec<usize>,
    /// Sum of capacities of edges leaving the component.
    sum: i64,
}

/// Nagamochi-Ibaraki minimum cut algorithm. Each phase builds a
/// maximum adjacency ordering of the contracted graph, evaluates the
/// cut value of every prefix, and contracts every edge whose recorded
/// cut value is at least the phase minimum, so few phases are needed
/// in practice.
pub struct NagamochiIbaraki {
    n: usize,
    edges: Vec<(usize, usize, i64)>,
    components: Vec<Component>,
    /// Weight between component indices i < j.
    weights: HashMap<(usize, usize), i64>,
    min_cut: i64,
    cut_map: Vec<bool>,
    finished: bool,
}

impl NagamochiIbaraki {
    /// `edges` are `(u, v, capacity)` triples of an undirected graph.
    pub fn new(node_count: usize, edges: &[(usize, usize, i64)]) -> Self {
        for &(u, v, _) in edges {
            assert!(u < node_count && v < node_count);
        }
        NagamochiIbaraki {
            n: node_count,
            edges: edges.to_vec(),
            components: Vec::new(),
            weights: HashMap::new(),
            min_cut: i64::MAX,
            cut_map: vec![false; node_count],
            finished: false,
        }
    }

    /// Unit capacity on every edge (upstream `SetUnitCapacity`).
    pub fn new_unit_capacity(node_count: usize, edges: &[(usize, usize)]) -> Self {
        let weighted: Vec<(usize, usize, i64)> =
            edges.iter().map(|&(u, v)| (u, v, 1)).collect();
        Self::new(node_count, &weighted)
    }

    fn weight(&self, a: usize, b: usize) -> i64 {
        if a == b {
            return 0;
        }
        let key = if a < b { (a, b) } else { (b, a) };
        self.weights.get(&key).copied().unwrap_or(0)
    }

    /// Initializes the contracted graph with singleton components and
    /// seeds the best cut with the minimum-degree node, as upstream.
    pub fn init(&mut self) {
        self.components = (0..self.n)
            .map(|v| Component {
                members: vec![v],
                sum: 0,
            })
            .collect();
        self.weights.clear();
        for &(u, v, cap) in &self.edges {
            if u == v {
                continue;
            }
            self.components[u].sum += cap;
            self.components[v].sum += cap;
            let key = if u < v { (u, v) } else { (v, u) };
            *self.weights.entry(key).or_insert(0) += cap;
        }
        self.cut_map = vec![false; self.n];
        self.min_cut = i64::MAX;
        let mut cut_node = None;
        for (i, c) in self.components.iter().enumerate() {
            if c.sum < self.min_cut {
                self.min_cut = c.sum;
                cut_node = Some(i);
            }
        }
        if let Some(i) = cut_node {
            self.cut_map[i] = true;
        }
        self.finished = self.n <= 1 || self.min_cut == 0;
    }

    /// Processes the next phase; returns `true` when the algorithm
    /// has finished. Must be called at most `n - 1` times after init.
    pub fn process_next_phase(&mut self) -> bool {
        if self.finished {
            return true;
        }
        let m = self.components.len();
        if m <= 1 {
            self.finished = true;
            return true;
        }

        // Maximum adjacency ordering from component 0: prio[v] is the
        // total capacity from v to the already ordered components.
        let mut ordered = vec![false; m];
        let mut prio = vec![0i64; m];
        let mut in_heap = vec![false; m];
        // Cut value recorded for an edge when its later endpoint's
        // priority is raised through it (upstream EdgeData::cut).
        let mut edge_cut: HashMap<(usize, usize), i64> = HashMap::new();
        let mut order: Vec<usize> = Vec::with_capacity(m);
        in_heap[0] = true;
        prio[0] = 0;
        let mut alpha: i64 = 0; // cut value of the ordered prefix
        let mut pmc: i64 = i64::MAX; // phase minimum cut
        let mut sep = 0usize; // prefix length achieving pmc
        loop {
            // Pop the in-heap component of maximum priority.
            let mut best: Option<usize> = None;
            for v in 0..m {
                if in_heap[v] && !ordered[v] && best.map_or(true, |b| prio[v] > prio[b]) {
                    best = Some(v);
                }
            }
            let Some(node) = best else { break };
            let v = prio[node];
            ordered[node] = true;
            for other in 0..m {
                if other == node || ordered[other] {
                    continue;
                }
                let w = self.weight(node, other);
                if w == 0 && !in_heap[other] {
                    continue;
                }
                if w != 0 {
                    prio[other] += w;
                    in_heap[other] = true;
                    let key = if node < other {
                        (node, other)
                    } else {
                        (other, node)
                    };
                    edge_cut.insert(key, prio[other]);
                }
            }
            alpha += self.components[node].sum;
            alpha -= 2 * v;
            order.push(node);
            if order.len() < m && alpha < pmc {
                pmc = alpha;
                sep = order.len();
            }
        }

        if order.len() < m {
            // Disconnected: the ordered part is a zero cut.
            self.cut_map = vec![false; self.n];
            for &c in &order {
                for &member in &self.components[c].members {
                    self.cut_map[member] = true;
                }
            }
            self.min_cut = 0;
            self.finished = true;
            return true;
        }

        if pmc < self.min_cut {
            self.cut_map = vec![false; self.n];
            for &c in &order[..sep] {
                for &member in &self.components[c].members {
                    self.cut_map[member] = true;
                }
            }
            self.min_cut = pmc;
        }

        // Contract every edge whose cut value reaches the phase
        // minimum; such edges cross no minimum cut of this phase.
        let mut parent: Vec<usize> = (0..m).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        for (&(a, b), &cut) in &edge_cut {
            if cut >= pmc {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                if ra != rb {
                    parent[ra] = rb;
                }
            }
        }
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for c in 0..m {
            let r = find(&mut parent, c);
            groups.entry(r).or_default().push(c);
        }
        if groups.len() == m {
            // No contraction happened; fall back to contracting the
            // last two ordered components (the classic phase step) so
            // the algorithm always progresses.
            let (a, b) = (order[m - 2], order[m - 1]);
            let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
            parent[ra] = rb;
            groups.clear();
            for c in 0..m {
                let r = find(&mut parent, c);
                groups.entry(r).or_default().push(c);
            }
        }

        // Rebuild components and inter-component weights.
        let mut new_index = vec![0usize; m];
        let mut new_components: Vec<Component> = Vec::new();
        let mut roots: Vec<usize> = groups.keys().copied().collect();
        roots.sort_unstable();
        for root in roots {
            let idx = new_components.len();
            let mut members = Vec::new();
            for &c in &groups[&root] {
                new_index[c] = idx;
                members.extend_from_slice(&self.components[c].members);
            }
            new_components.push(Component { members, sum: 0 });
        }
        let mut new_weights: HashMap<(usize, usize), i64> = HashMap::new();
        for (&(a, b), &w) in &self.weights {
            let (na, nb) = (new_index[a], new_index[b]);
            if na == nb {
                continue;
            }
            new_components[na].sum += w;
            new_components[nb].sum += w;
            let key = if na < nb { (na, nb) } else { (nb, na) };
            *new_weights.entry(key).or_insert(0) += w;
        }
        self.components = new_components;
        self.weights = new_weights;

        if self.components.len() == 1 {
            self.finished = true;
            return true;
        }
        false
    }

    /// Executes the algorithm; `init` must be called first.
    pub fn start(&mut self) {
        while !self.process_next_phase() {}
    }

    /// Runs the algorithm: init + start.
    pub fn run(&mut self) {
        self.init();
        self.start();
    }

    /// The minimum cut value (after at least one phase, the value of
    /// a valid cut).
    pub fn min_cut_value(&self) -> i64 {
        self.min_cut
    }

    /// Writes one side of a minimum cut into `cut_map` (true = in the
    /// cut set) and returns the cut value.
    pub fn min_cut_map(&self, cut_map: &mut [bool]) -> i64 {
        cut_map.copy_from_slice(&self.cut_map);
        self.min_cut_value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut_value(n: usize, edges: &[(usize, usize, i64)], side: &[bool]) -> i64 {
        let _ = n;
        edges
            .iter()
            .filter(|&&(u, v, _)| side[u] != side[v])
            .map(|&(_, _, c)| c)
            .sum()
    }

    #[test]
    fn triangle() {
        // Isolate node 2: cut 1 + 1 = 2.
        let edges = [(0, 1, 10), (1, 2, 1), (2, 0, 1)];
        let mut ni = NagamochiIbaraki::new(3, &edges);
        ni.run();
        assert_eq!(ni.min_cut_value(), 2);
        let mut side = [false; 3];
        assert_eq!(ni.min_cut_map(&mut side), 2);
        assert_eq!(cut_value(3, &edges, &side), 2);
    }

    #[test]
    fn square_with_diagonal() {
        let edges = [(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 0, 1), (0, 2, 10)];
        let mut ni = NagamochiIbaraki::new(4, &edges);
        ni.run();
        assert_eq!(ni.min_cut_value(), 2);
        let mut side = [false; 4];
        ni.min_cut_map(&mut side);
        assert_eq!(cut_value(4, &edges, &side), 2);
    }

    #[test]
    fn path_and_pair_and_disconnected() {
        let mut ni = NagamochiIbaraki::new(3, &[(0, 1, 3), (1, 2, 1)]);
        ni.run();
        assert_eq!(ni.min_cut_value(), 1);

        let mut ni = NagamochiIbaraki::new(2, &[(0, 1, 5), (0, 1, 2)]);
        ni.run();
        assert_eq!(ni.min_cut_value(), 7); // parallel edges summed

        let mut ni = NagamochiIbaraki::new_unit_capacity(4, &[(0, 1), (2, 3)]);
        ni.run();
        assert_eq!(ni.min_cut_value(), 0);
    }

    #[test]
    fn two_clusters() {
        // Two triangles (weight 5 inside) joined by a single bridge 2.
        let edges = [
            (0, 1, 5),
            (1, 2, 5),
            (2, 0, 5),
            (3, 4, 5),
            (4, 5, 5),
            (5, 3, 5),
            (2, 3, 2),
        ];
        let mut ni = NagamochiIbaraki::new(6, &edges);
        ni.init();
        ni.start();
        assert_eq!(ni.min_cut_value(), 2);
        let mut side = [false; 6];
        ni.min_cut_map(&mut side);
        assert_eq!(cut_value(6, &edges, &side), 2);
    }
}
