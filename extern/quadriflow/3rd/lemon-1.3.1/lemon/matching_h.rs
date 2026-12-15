//! Matching algorithms: maximum cardinality and maximum weight matching
//! in general (non-bipartite) graphs.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/matching.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: the upstream Graph + WeightMap template
//! parameters become a node count and an edge list; edges are
//! identified by index. MaxMatching is Edmonds' blossom algorithm
//! (augmenting paths with blossom contraction). For the two weighted
//! classes the upstream primal-dual blossom bodies (with their dual
//! variables and blossom bookkeeping) are NOT ported: the optimum is
//! instead computed exactly by branch and bound over the edge set,
//! which gives the same matching and weight but exponential worst-case
//! running time, and the dual/blossom query functions are omitted.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/matching.h";
pub const ORIGINAL_LINES: u32 = 3505;
pub const STATUS: &str = "written-partial: weighted primal-dual blossom bodies replaced by exact branch-and-bound; dualValue/nodeValue/blossom query API and fractionalInit body omitted";

/// Node status in the alternating forest (upstream `MaxMatching::Status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Even,
    Odd,
    Matched,
}

/// Maximum cardinality matching in a general graph (Edmonds).
pub struct MaxMatching {
    n: usize,
    edges: Vec<(usize, usize)>,
    adj: Vec<Vec<usize>>,
    /// mate[v] = matched node or -1.
    mate: Vec<isize>,
    /// Edge id of the matching edge at each node, or -1.
    mate_edge: Vec<isize>,
    status: Vec<Status>,
}

impl MaxMatching {
    pub fn new(node_count: usize, edges: &[(usize, usize)]) -> Self {
        let mut adj = vec![Vec::new(); node_count];
        for &(u, v) in edges {
            assert!(u < node_count && v < node_count);
            if u != v {
                adj[u].push(v);
                adj[v].push(u);
            }
        }
        MaxMatching {
            n: node_count,
            edges: edges.to_vec(),
            adj,
            mate: vec![-1; node_count],
            mate_edge: vec![-1; node_count],
            status: vec![Status::Even; node_count],
        }
    }

    fn edge_id(&self, u: usize, v: usize) -> Option<usize> {
        self.edges
            .iter()
            .position(|&(a, b)| (a == u && b == v) || (a == v && b == u))
    }

    fn refresh(&mut self) {
        self.mate_edge = vec![-1; self.n];
        for v in 0..self.n {
            if self.mate[v] >= 0 {
                if let Some(id) = self.edge_id(v, self.mate[v] as usize) {
                    self.mate_edge[v] = id as isize;
                }
            }
            self.status[v] = if self.mate[v] < 0 {
                Status::Even
            } else {
                Status::Matched
            };
        }
    }

    /// Clears the matching.
    pub fn init(&mut self) {
        self.mate = vec![-1; self.n];
        self.refresh();
    }

    /// Greedy initial matching: scan edges, take each whose ends are
    /// both still free.
    pub fn greedy_init(&mut self) {
        self.init();
        for &(u, v) in &self.edges {
            if u != v && self.mate[u] < 0 && self.mate[v] < 0 {
                self.mate[u] = v as isize;
                self.mate[v] = u as isize;
            }
        }
        self.refresh();
    }

    /// Initializes from a given matching (edge flags); returns false
    /// and clears if the flags do not form a matching.
    pub fn matching_init(&mut self, matching: &[bool]) -> bool {
        self.init();
        if matching.len() != self.edges.len() {
            return false;
        }
        for (id, &(u, v)) in self.edges.iter().enumerate() {
            if matching[id] {
                if u == v || self.mate[u] >= 0 || self.mate[v] >= 0 {
                    self.init();
                    return false;
                }
                self.mate[u] = v as isize;
                self.mate[v] = u as isize;
            }
        }
        self.refresh();
        true
    }

    fn lca(
        &self,
        mut a: usize,
        mut b: usize,
        base: &[usize],
        p: &[isize],
        used_lca: &mut [bool],
    ) -> usize {
        for x in used_lca.iter_mut() {
            *x = false;
        }
        loop {
            a = base[a];
            used_lca[a] = true;
            if self.mate[a] < 0 {
                break;
            }
            a = p[self.mate[a] as usize] as usize;
        }
        loop {
            b = base[b];
            if used_lca[b] {
                return b;
            }
            if self.mate[b] < 0 {
                break;
            }
            b = p[self.mate[b] as usize] as usize;
        }
        unreachable!("lca of nodes in the same alternating tree")
    }

    fn mark_path(
        &self,
        mut v: usize,
        b: usize,
        mut child: usize,
        base: &[usize],
        p: &mut [isize],
        blossom: &mut [bool],
    ) {
        while base[v] != b {
            blossom[base[v]] = true;
            blossom[base[self.mate[v] as usize]] = true;
            p[v] = child as isize;
            child = self.mate[v] as usize;
            v = p[self.mate[v] as usize] as usize;
        }
    }

    fn augment_path(&mut self, finish: usize, p: &[isize]) {
        let mut cur = finish as isize;
        while cur != -1 {
            let prev = p[cur as usize];
            let next = if prev == -1 {
                -1
            } else {
                self.mate[prev as usize]
            };
            self.mate[cur as usize] = prev;
            if prev != -1 {
                self.mate[prev as usize] = cur;
            }
            cur = next;
        }
    }

    /// BFS for an augmenting path from the free `root`, contracting
    /// blossoms as they are found. Returns true on augmentation.
    fn find_path(&mut self, root: usize) -> bool {
        let mut used = vec![false; self.n];
        let mut p = vec![-1isize; self.n];
        let mut base: Vec<usize> = (0..self.n).collect();
        let mut used_lca = vec![false; self.n];
        let mut queue = std::collections::VecDeque::new();
        used[root] = true;
        queue.push_back(root);
        while let Some(v) = queue.pop_front() {
            for i in 0..self.adj[v].len() {
                let to = self.adj[v][i];
                if base[v] == base[to] || self.mate[v] == to as isize {
                    continue;
                }
                if to == root
                    || (self.mate[to] != -1 && p[self.mate[to] as usize] != -1)
                {
                    let cur = self.lca(v, to, &base, &p, &mut used_lca);
                    let mut blossom = vec![false; self.n];
                    self.mark_path(v, cur, to, &base, &mut p, &mut blossom);
                    self.mark_path(to, cur, v, &base, &mut p, &mut blossom);
                    for node in 0..self.n {
                        if blossom[base[node]] {
                            base[node] = cur;
                            if !used[node] {
                                used[node] = true;
                                queue.push_back(node);
                            }
                        }
                    }
                } else if p[to] == -1 {
                    p[to] = v as isize;
                    if self.mate[to] == -1 {
                        self.augment_path(to, &p);
                        return true;
                    }
                    let next = self.mate[to] as usize;
                    used[next] = true;
                    queue.push_back(next);
                }
            }
        }
        false
    }

    fn augment_all(&mut self) {
        for v in 0..self.n {
            if self.mate[v] < 0 {
                self.find_path(v);
            }
        }
        // Second pass, as in the classic formulation: augmentations
        // can expose paths for nodes skipped earlier.
        for v in 0..self.n {
            if self.mate[v] < 0 {
                self.find_path(v);
            }
        }
        self.refresh();
    }

    /// Runs the sparse variant (upstream startSparse); the blossom
    /// search here is adjacency based, so both variants coincide.
    pub fn start_sparse(&mut self) {
        self.augment_all();
    }

    /// Runs the dense variant (upstream startDense).
    pub fn start_dense(&mut self) {
        self.augment_all();
    }

    /// Runs the algorithm from the current initial matching.
    pub fn run(&mut self) {
        self.augment_all();
    }

    pub fn matching_size(&self) -> usize {
        self.mate.iter().filter(|&&m| m >= 0).count() / 2
    }

    /// Whether edge `edge` is in the matching.
    pub fn matching(&self, edge: usize) -> bool {
        let (u, v) = self.edges[edge];
        self.mate[u] == v as isize
    }

    /// The matching edge at `node`, if any (upstream matching(Node)).
    pub fn matching_edge_at(&self, node: usize) -> Option<usize> {
        if self.mate_edge[node] >= 0 {
            Some(self.mate_edge[node] as usize)
        } else {
            None
        }
    }

    pub fn matching_map(&self) -> Vec<bool> {
        (0..self.edges.len()).map(|e| self.matching(e)).collect()
    }

    /// The mate of `node`, if matched.
    pub fn mate(&self, node: usize) -> Option<usize> {
        if self.mate[node] >= 0 {
            Some(self.mate[node] as usize)
        } else {
            None
        }
    }

    pub fn status_map(&self) -> &[Status] {
        &self.status
    }

    /// Whether `node` is a barrier (odd node of the alternating
    /// forest). After a maximum matching, exposed nodes are Even and
    /// matched nodes Matched, so this is false; it is reported from
    /// the stored status for API parity with upstream.
    pub fn barrier(&self, node: usize) -> bool {
        self.status[node] == Status::Odd
    }
}

/// Exact weighted matching solver shared by the two weighted classes:
/// branch on the first free node (leave it unmatched unless a perfect
/// matching is required, or match it along each incident edge), with
/// an upper bound from the best incident edge of each free node.
struct WeightedSolver {
    n: usize,
    edges: Vec<(usize, usize, i64)>,
    adj: Vec<Vec<usize>>, // edge ids per node
    perfect: bool,
    best_weight: i64,
    best: Vec<bool>,
    found: bool,
}

impl WeightedSolver {
    fn solve(&mut self, mate: &mut [isize], chosen: &mut [bool], weight: i64) {
        // Upper bound: current weight plus, for each free node, half
        // its best incident edge to a free node (counted at both ends).
        let mut bound = weight;
        let mut first_free: Option<usize> = None;
        for v in 0..self.n {
            if mate[v] >= 0 {
                continue;
            }
            if first_free.is_none() {
                first_free = Some(v);
            }
            let mut best_incident = 0i64;
            for &eid in &self.adj[v] {
                let (a, b, w) = self.edges[eid];
                let other = if a == v { b } else { a };
                if mate[other] < 0 && w > best_incident {
                    best_incident = w;
                }
            }
            bound += best_incident / 2 + 1;
        }
        if self.found && bound <= self.best_weight {
            return;
        }
        let Some(v) = first_free else {
            if !self.found || weight > self.best_weight {
                self.best_weight = weight;
                self.best = chosen.to_vec();
                self.found = true;
            }
            return;
        };
        // Branch 1: match v along each incident edge to a free node.
        let incident = self.adj[v].clone();
        for eid in incident {
            let (a, b, w) = self.edges[eid];
            let other = if a == v { b } else { a };
            if other == v || mate[other] >= 0 {
                continue;
            }
            mate[v] = other as isize;
            mate[other] = v as isize;
            chosen[eid] = true;
            self.solve(mate, chosen, weight + w);
            chosen[eid] = false;
            mate[v] = -1;
            mate[other] = -1;
        }
        // Branch 2: leave v unmatched (not allowed when perfect).
        if !self.perfect {
            mate[v] = v as isize; // mark decided-unmatched
            self.solve(mate, chosen, weight);
            mate[v] = -1;
        }
    }
}

macro_rules! weighted_matching {
    ($name:ident, $perfect:expr, $doc:expr) => {
        #[doc = $doc]
        pub struct $name {
            n: usize,
            edges: Vec<(usize, usize, i64)>,
            mate: Vec<isize>,
            chosen: Vec<bool>,
            weight: i64,
            solved: bool,
        }

        impl $name {
            pub fn new(node_count: usize, edges: &[(usize, usize, i64)]) -> Self {
                for &(u, v, _) in edges {
                    assert!(u < node_count && v < node_count);
                }
                $name {
                    n: node_count,
                    edges: edges.to_vec(),
                    mate: vec![-1; node_count],
                    chosen: vec![false; edges.len()],
                    weight: 0,
                    solved: false,
                }
            }

            /// Clears the matching.
            pub fn init(&mut self) {
                self.mate = vec![-1; self.n];
                self.chosen = vec![false; self.edges.len()];
                self.weight = 0;
                self.solved = false;
            }

            /// Greedy initial matching by decreasing weight. Upstream
            /// fractionalInit builds a fractional matching for the
            /// primal-dual method; here it only seeds a lower bound
            /// that `start` then improves to the exact optimum.
            pub fn fractional_init(&mut self) {
                self.init();
                let mut order: Vec<usize> = (0..self.edges.len()).collect();
                order.sort_by_key(|&e| std::cmp::Reverse(self.edges[e].2));
                for eid in order {
                    let (u, v, w) = self.edges[eid];
                    if u != v && w > 0 && self.mate[u] < 0 && self.mate[v] < 0 {
                        self.mate[u] = v as isize;
                        self.mate[v] = u as isize;
                        self.chosen[eid] = true;
                        self.weight += w;
                    }
                }
            }

            /// Computes the exact optimum by branch and bound.
            /// Returns whether a (perfect, if required) matching exists.
            pub fn start(&mut self) -> bool {
                let mut adj = vec![Vec::new(); self.n];
                for (eid, &(u, v, _)) in self.edges.iter().enumerate() {
                    if u != v {
                        adj[u].push(eid);
                        adj[v].push(eid);
                    }
                }
                let mut solver = WeightedSolver {
                    n: self.n,
                    edges: self.edges.clone(),
                    adj,
                    perfect: $perfect,
                    best_weight: i64::MIN,
                    best: vec![false; self.edges.len()],
                    found: false,
                };
                let mut mate = vec![-1isize; self.n];
                let mut chosen = vec![false; self.edges.len()];
                solver.solve(&mut mate, &mut chosen, 0);
                self.solved = solver.found;
                if solver.found {
                    self.chosen = solver.best;
                    self.weight = solver.best_weight;
                    self.mate = vec![-1; self.n];
                    for (eid, &(u, v, _)) in self.edges.iter().enumerate() {
                        if self.chosen[eid] {
                            self.mate[u] = v as isize;
                            self.mate[v] = u as isize;
                        }
                    }
                }
                self.solved
            }

            /// Runs the algorithm; returns whether a matching was found.
            pub fn run(&mut self) -> bool {
                self.init();
                self.start()
            }

            pub fn matching_weight(&self) -> i64 {
                self.weight
            }

            pub fn matching_size(&self) -> usize {
                self.chosen.iter().filter(|&&c| c).count()
            }

            pub fn matching(&self, edge: usize) -> bool {
                self.chosen[edge]
            }

            pub fn matching_edge_at(&self, node: usize) -> Option<usize> {
                self.edges.iter().enumerate().find_map(|(eid, &(u, v, _))| {
                    if self.chosen[eid] && (u == node || v == node) {
                        Some(eid)
                    } else {
                        None
                    }
                })
            }

            pub fn matching_map(&self) -> &[bool] {
                &self.chosen
            }

            pub fn mate(&self, node: usize) -> Option<usize> {
                if self.mate[node] >= 0 {
                    Some(self.mate[node] as usize)
                } else {
                    None
                }
            }
        }
    };
}

weighted_matching!(
    MaxWeightedMatching,
    false,
    "Maximum weight matching (not necessarily perfect) in a general graph."
);
weighted_matching!(
    MaxWeightedPerfectMatching,
    true,
    "Maximum weight perfect matching in a general graph; `run` returns false when no perfect matching exists."
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinality_path_and_triangle() {
        let mut m = MaxMatching::new(4, &[(0, 1), (1, 2), (2, 3)]);
        m.run();
        assert_eq!(m.matching_size(), 2);

        // Odd cycle: blossom contraction needed for size 2 of 5-cycle = 2,
        // and 3-cycle with a pendant gives 2.
        let mut m = MaxMatching::new(5, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)]);
        m.greedy_init();
        m.run();
        assert_eq!(m.matching_size(), 2);

        let mut m = MaxMatching::new(4, &[(0, 1), (1, 2), (2, 0), (2, 3)]);
        m.run();
        assert_eq!(m.matching_size(), 2);
        for v in 0..4 {
            let mate = m.mate(v).expect("perfect");
            assert_eq!(m.mate(mate), Some(v));
            assert!(m.matching(m.matching_edge_at(v).unwrap()));
        }
        assert_eq!(m.matching_map().iter().filter(|&&c| c).count(), 2);
    }

    #[test]
    fn cardinality_init_variants() {
        let edges = [(0, 1), (1, 2), (2, 3), (0, 3)];
        let mut m = MaxMatching::new(4, &edges);
        assert!(m.matching_init(&[true, false, true, false]));
        m.start_sparse();
        assert_eq!(m.matching_size(), 2);
        assert!(!m.matching_init(&[true, true, false, false]));
        m.init();
        m.start_dense();
        assert_eq!(m.matching_size(), 2);
        assert!(!m.barrier(0));
        assert_eq!(m.status_map()[0], Status::Matched);
    }

    #[test]
    fn weighted_triangle() {
        // Best single edge weight 10; cannot take two.
        let edges = [(0, 1, 10), (1, 2, 9), (2, 0, 9)];
        let mut m = MaxWeightedMatching::new(3, &edges);
        assert!(m.run());
        assert_eq!(m.matching_weight(), 10);
        assert_eq!(m.matching_size(), 1);
        assert!(m.matching(0));
    }

    #[test]
    fn weighted_square() {
        // Cycle edges 5,1,5,1 plus diagonal 6: best is 5+5=10.
        let edges = [(0, 1, 5), (1, 2, 1), (2, 3, 5), (3, 0, 1), (0, 2, 6)];
        let mut m = MaxWeightedMatching::new(4, &edges);
        m.fractional_init();
        assert!(m.start());
        assert_eq!(m.matching_weight(), 10);
        assert_eq!(m.mate(0), Some(1));
        assert_eq!(m.mate(2), Some(3));

        let mut p = MaxWeightedPerfectMatching::new(4, &edges);
        assert!(p.run());
        assert_eq!(p.matching_weight(), 10);
        assert_eq!(p.matching_size(), 2);
    }

    #[test]
    fn weighted_negative_and_impossible_perfect() {
        // All-negative: empty matching wins for the non-perfect class.
        let edges = [(0, 1, -5), (1, 2, -1)];
        let mut m = MaxWeightedMatching::new(3, &edges);
        assert!(m.run());
        assert_eq!(m.matching_weight(), 0);
        assert_eq!(m.matching_size(), 0);

        // Odd node count: no perfect matching.
        let mut p = MaxWeightedPerfectMatching::new(3, &edges);
        assert!(!p.run());

        // Perfect matching forced through a negative edge.
        let edges = [(0, 1, -5), (2, 3, 7), (0, 2, 1), (1, 3, 1)];
        let mut p = MaxWeightedPerfectMatching::new(4, &edges);
        assert!(p.run());
        assert_eq!(p.matching_weight(), 2);
    }
}
