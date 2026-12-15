//! NetworkSimplex: minimum cost flow problem solver.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/network_simplex.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Nodes
//! and arcs are `usize` ids; values and costs are `i64`.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/network_simplex.h";
pub const ORIGINAL_LINES: u32 = 1659;
pub const STATUS: &str = "written-partial: primal network-simplex pivot internals (FirstEligible/BestEligible/BlockSearch/CandidateList/AlteringList pivot rules, spanning-tree basis) replaced by negative-cycle canceling plus successive shortest augmenting paths, so PivotRule is accepted but does not change the algorithm; lower/upper bounds, GEQ/LEQ supply types, infeasible/unbounded detection, flow/potential/totalCost queries ported";

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Outcome of `run()`, mirroring the upstream enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemType {
    Infeasible,
    Optimal,
    Unbounded,
}

/// Direction of the supply constraints: net outflow of a node is
/// >= supply (`Geq`, the upstream default) or <= supply (`Leq`).
/// Equality is the special case where supplies sum to zero and the
/// optimum saturates them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupplyType {
    Geq,
    Leq,
}

/// Pivot rule selection, accepted for API compatibility; see STATUS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotRule {
    FirstEligible,
    BestEligible,
    BlockSearch,
    CandidateList,
    AlteringList,
}

const INF: i64 = i64::MAX / 4;

#[derive(Clone, Debug)]
struct ArcRec {
    source: usize,
    target: usize,
    lower: i64,
    upper: i64,
    cost: i64,
}

/// Residual edge for the internal flow network.
#[derive(Clone, Debug)]
struct Edge {
    to: usize,
    rev: usize,
    cap: i64,
    cost: i64,
    /// Original arc id, or usize::MAX for auxiliary edges.
    arc: usize,
}

/// Minimum cost flow: given arc lower/upper bounds and costs and
/// node supplies, find flows minimizing total cost subject to the
/// supply constraints. Solved exactly (integral data, integral flow)
/// by lower-bound transformation, negative-cycle canceling, and
/// successive shortest augmenting paths with potentials.
#[derive(Clone, Debug)]
pub struct NetworkSimplex {
    node_count: usize,
    arcs: Vec<ArcRec>,
    supply: Vec<i64>,
    supply_type: SupplyType,
    pivot_rule: PivotRule,
    flow: Vec<i64>,
    potential: Vec<i64>,
    total_cost: i64,
    result: Option<ProblemType>,
}

impl NetworkSimplex {
    pub fn new(node_count: usize) -> Self {
        NetworkSimplex {
            node_count,
            arcs: Vec::new(),
            supply: vec![0; node_count],
            supply_type: SupplyType::Geq,
            pivot_rule: PivotRule::BlockSearch,
            flow: Vec::new(),
            potential: vec![0; node_count],
            total_cost: 0,
            result: None,
        }
    }

    pub fn add_arc(&mut self, source: usize, target: usize) -> usize {
        let id = self.arcs.len();
        self.arcs.push(ArcRec {
            source,
            target,
            lower: 0,
            upper: INF,
            cost: 0,
        });
        self.flow.push(0);
        id
    }

    /// Convenience: add an arc with bounds and cost in one call.
    pub fn add_arc_with(
        &mut self,
        source: usize,
        target: usize,
        lower: i64,
        upper: i64,
        cost: i64,
    ) -> usize {
        let id = self.add_arc(source, target);
        self.arcs[id].lower = lower;
        self.arcs[id].upper = upper;
        self.arcs[id].cost = cost;
        id
    }

    pub fn set_lower(&mut self, arc: usize, lower: i64) {
        self.arcs[arc].lower = lower;
    }

    pub fn set_upper(&mut self, arc: usize, upper: i64) {
        self.arcs[arc].upper = upper;
    }

    pub fn set_cost(&mut self, arc: usize, cost: i64) {
        self.arcs[arc].cost = cost;
    }

    pub fn set_supply(&mut self, node: usize, supply: i64) {
        self.supply[node] = supply;
    }

    pub fn supply(&self, node: usize) -> i64 {
        self.supply[node]
    }

    pub fn set_supply_type(&mut self, supply_type: SupplyType) {
        self.supply_type = supply_type;
    }

    pub fn set_pivot_rule(&mut self, rule: PivotRule) {
        self.pivot_rule = rule;
    }

    pub fn pivot_rule(&self) -> PivotRule {
        self.pivot_rule
    }

    /// Clear supplies and bounds back to defaults (upstream
    /// resetParams); arcs themselves are kept.
    pub fn reset_params(&mut self) {
        for s in &mut self.supply {
            *s = 0;
        }
        for a in &mut self.arcs {
            a.lower = 0;
            a.upper = INF;
            a.cost = 0;
        }
        self.result = None;
    }

    /// Clear the computed solution (upstream reset).
    pub fn reset(&mut self) {
        for f in &mut self.flow {
            *f = 0;
        }
        self.total_cost = 0;
        self.result = None;
    }

    pub fn flow(&self, arc: usize) -> i64 {
        self.flow[arc]
    }

    pub fn potential(&self, node: usize) -> i64 {
        self.potential[node]
    }

    pub fn total_cost(&self) -> i64 {
        self.total_cost
    }

    fn add_edge(graph: &mut [Vec<Edge>], from: usize, to: usize, cap: i64, cost: i64, arc: usize) {
        let fwd = Edge {
            to,
            rev: graph[to].len(),
            cap,
            cost,
            arc,
        };
        let rev = Edge {
            to: from,
            rev: graph[from].len(),
            cap: 0,
            cost: -cost,
            arc: usize::MAX,
        };
        graph[from].push(fwd);
        graph[to].push(rev);
    }

    /// Bellman-Ford negative-cycle canceling on the residual graph.
    /// Returns false iff a negative cycle with infinite capacity is
    /// found (unbounded). Each cancel saturates at least one edge.
    fn cancel_negative_cycles(graph: &mut [Vec<Edge>]) -> bool {
        let n = graph.len();
        loop {
            // dist all zero: detects a negative cycle anywhere.
            let mut dist = vec![0i64; n];
            let mut parent: Vec<Option<(usize, usize)>> = vec![None; n];
            let mut updated = usize::MAX;
            for _ in 0..n {
                updated = usize::MAX;
                for v in 0..n {
                    for (i, e) in graph[v].iter().enumerate() {
                        if e.cap > 0 && dist[e.to] > dist[v] + e.cost {
                            dist[e.to] = dist[v] + e.cost;
                            parent[e.to] = Some((v, i));
                            updated = e.to;
                        }
                    }
                }
                if updated == usize::MAX {
                    break;
                }
            }
            if updated == usize::MAX {
                return true; // no negative cycle
            }
            // Walk parents to land on the cycle, then collect it.
            let mut v = updated;
            for _ in 0..n {
                v = parent[v].unwrap().0;
            }
            let mut cycle: Vec<(usize, usize)> = Vec::new();
            let mut cur = v;
            loop {
                let (p, ei) = parent[cur].unwrap();
                cycle.push((p, ei));
                cur = p;
                if cur == v {
                    break;
                }
            }
            let bottleneck = cycle
                .iter()
                .map(|&(p, ei)| graph[p][ei].cap)
                .min()
                .unwrap();
            if bottleneck >= INF / 2 {
                return false; // unbounded
            }
            for &(p, ei) in &cycle {
                let to = graph[p][ei].to;
                let rev = graph[p][ei].rev;
                graph[p][ei].cap -= bottleneck;
                graph[to][rev].cap += bottleneck;
            }
        }
    }

    /// Solve the problem. Returns the problem type, as upstream.
    pub fn run(&mut self) -> ProblemType {
        let result = self.solve();
        self.result = Some(result);
        result
    }

    pub fn run_with_pivot_rule(&mut self, rule: PivotRule) -> ProblemType {
        self.pivot_rule = rule;
        self.run()
    }

    fn solve(&mut self) -> ProblemType {
        let n = self.node_count;
        // Node layout: 0..n real, n = dummy (inequality slack),
        // n+1 = super source, n+2 = super sink.
        let dummy = n;
        let ss = n + 1;
        let tt = n + 2;
        let total = n + 3;

        // Balance b[v] = required net outflow after lower bounds.
        let mut balance = self.supply.clone();
        balance.push(0); // dummy
        for a in &self.arcs {
            if a.lower > a.upper {
                return ProblemType::Infeasible;
            }
            balance[a.source] -= a.lower;
            balance[a.target] += a.lower;
        }
        // Inequality slack through the dummy node: for Geq the dummy
        // may send extra flow into real nodes (raising their net
        // outflow); for Leq real nodes may send into the dummy.
        let supply_sum: i64 = self.supply.iter().sum();
        match self.supply_type {
            SupplyType::Geq => {
                if supply_sum > 0 {
                    return ProblemType::Infeasible;
                }
                balance[dummy] = -supply_sum;
            }
            SupplyType::Leq => {
                if supply_sum < 0 {
                    return ProblemType::Infeasible;
                }
                balance[dummy] = -supply_sum;
            }
        }

        let mut graph: Vec<Vec<Edge>> = vec![Vec::new(); total];
        // Remember where each original arc's forward edge lives so
        // flow can be read back: (from, edge index, capacity).
        let mut arc_edge: Vec<(usize, usize, i64)> = Vec::with_capacity(self.arcs.len());
        for (id, a) in self.arcs.iter().enumerate() {
            let cap = a.upper - a.lower;
            arc_edge.push((a.source, graph[a.source].len(), cap));
            Self::add_edge(&mut graph, a.source, a.target, cap, a.cost, id);
        }
        for v in 0..n {
            match self.supply_type {
                SupplyType::Geq => Self::add_edge(&mut graph, dummy, v, INF, 0, usize::MAX),
                SupplyType::Leq => Self::add_edge(&mut graph, v, dummy, INF, 0, usize::MAX),
            }
        }
        // Super source/sink for balances. Note balance[dummy] uses
        // the supply sum, but lower bounds also shifted real
        // balances; total balance over real+dummy is zero because
        // lower-bound shifts cancel and dummy takes -supply_sum.
        let mut demand = 0i64;
        for v in 0..=n {
            if balance[v] > 0 {
                Self::add_edge(&mut graph, ss, v, balance[v], 0, usize::MAX);
                demand += balance[v];
            } else if balance[v] < 0 {
                Self::add_edge(&mut graph, v, tt, -balance[v], 0, usize::MAX);
            }
        }

        if !Self::cancel_negative_cycles(&mut graph) {
            return ProblemType::Unbounded;
        }

        // Initial potentials by Bellman-Ford from the super source
        // (negative arc costs may remain, but no negative cycles).
        let mut potential = vec![0i64; total];
        {
            let mut dist = vec![INF; total];
            dist[ss] = 0;
            for _ in 0..total {
                let mut changed = false;
                for v in 0..total {
                    if dist[v] == INF {
                        continue;
                    }
                    for e in &graph[v] {
                        if e.cap > 0 && dist[e.to] > dist[v] + e.cost {
                            dist[e.to] = dist[v] + e.cost;
                            changed = true;
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
            for v in 0..total {
                if dist[v] < INF {
                    potential[v] = dist[v];
                }
            }
        }

        // Successive shortest augmenting paths ss -> tt.
        let mut sent = 0i64;
        while sent < demand {
            let mut dist = vec![INF; total];
            let mut parent: Vec<Option<(usize, usize)>> = vec![None; total];
            dist[ss] = 0;
            let mut heap = BinaryHeap::from([(Reverse(0i64), ss)]);
            while let Some((Reverse(d), v)) = heap.pop() {
                if d != dist[v] {
                    continue;
                }
                for (i, e) in graph[v].iter().enumerate() {
                    if e.cap <= 0 {
                        continue;
                    }
                    let nd = d + e.cost + potential[v] - potential[e.to];
                    if nd < dist[e.to] {
                        dist[e.to] = nd;
                        parent[e.to] = Some((v, i));
                        heap.push((Reverse(nd), e.to));
                    }
                }
            }
            if dist[tt] == INF {
                return ProblemType::Infeasible;
            }
            for v in 0..total {
                if dist[v] < INF {
                    potential[v] += dist[v];
                }
            }
            let mut aug = demand - sent;
            let mut cur = tt;
            while cur != ss {
                let (p, ei) = parent[cur].unwrap();
                aug = aug.min(graph[p][ei].cap);
                cur = p;
            }
            let mut cur = tt;
            while cur != ss {
                let (p, ei) = parent[cur].unwrap();
                let to = graph[p][ei].to;
                let rev = graph[p][ei].rev;
                graph[p][ei].cap -= aug;
                graph[to][rev].cap += aug;
                cur = p;
            }
            sent += aug;
        }

        // Read back flows: lower bound plus what the residual lost.
        self.total_cost = 0;
        for (id, a) in self.arcs.iter().enumerate() {
            let (from, ei, cap) = arc_edge[id];
            let used = cap - graph[from][ei].cap;
            self.flow[id] = a.lower + used;
            self.total_cost += self.flow[id] * a.cost;
        }
        self.potential = potential[..n].to_vec();
        ProblemType::Optimal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transportation() {
        // Two supplies (10, 10), two demands (-12, -8).
        let mut ns = NetworkSimplex::new(4);
        ns.set_supply(0, 10);
        ns.set_supply(1, 10);
        ns.set_supply(2, -12);
        ns.set_supply(3, -8);
        let a = ns.add_arc_with(0, 2, 0, INF, 1);
        let b = ns.add_arc_with(0, 3, 0, INF, 5);
        let c = ns.add_arc_with(1, 2, 0, INF, 4);
        let d = ns.add_arc_with(1, 3, 0, INF, 2);
        assert_eq!(ns.run(), ProblemType::Optimal);
        // Cheapest: 0->2 x10, 1->3 x8, 1->2 x2 => 10+16+8 = 34.
        assert_eq!(ns.total_cost(), 34);
        assert_eq!(ns.flow(a), 10);
        assert_eq!(ns.flow(b), 0);
        assert_eq!(ns.flow(c), 2);
        assert_eq!(ns.flow(d), 8);
    }

    #[test]
    fn lower_bounds_and_capacities() {
        let mut ns = NetworkSimplex::new(3);
        ns.set_supply(0, 5);
        ns.set_supply(2, -5);
        let direct = ns.add_arc_with(0, 2, 0, 3, 10);
        let via1 = ns.add_arc_with(0, 1, 2, 10, 1);
        let via2 = ns.add_arc_with(1, 2, 0, 10, 1);
        assert_eq!(ns.run(), ProblemType::Optimal);
        // All 5 via node 1 at cost 2 each beats direct cost 10.
        assert_eq!(ns.flow(direct), 0);
        assert_eq!(ns.flow(via1), 5);
        assert_eq!(ns.flow(via2), 5);
        assert_eq!(ns.total_cost(), 10);
    }

    #[test]
    fn infeasible_and_unbounded() {
        let mut ns = NetworkSimplex::new(2);
        ns.set_supply(0, 5);
        ns.set_supply(1, -5);
        ns.add_arc_with(0, 1, 0, 3, 1);
        assert_eq!(ns.run(), ProblemType::Infeasible);

        // Negative cycle with infinite capacity: unbounded.
        let mut ns = NetworkSimplex::new(2);
        ns.add_arc_with(0, 1, 0, INF, -5);
        ns.add_arc_with(1, 0, 0, INF, 1);
        assert_eq!(ns.run(), ProblemType::Unbounded);

        // Same cycle capped: optimal saturates it.
        let mut ns = NetworkSimplex::new(2);
        let a = ns.add_arc_with(0, 1, 0, 7, -5);
        let b = ns.add_arc_with(1, 0, 0, 7, 1);
        assert_eq!(ns.run(), ProblemType::Optimal);
        assert_eq!(ns.flow(a), 7);
        assert_eq!(ns.flow(b), 7);
        assert_eq!(ns.total_cost(), -28);
    }

    #[test]
    fn leq_supply_type() {
        // Net outflow <= supply: node 0 may send at most 10, node 1
        // must receive at least... supply -4 means net <= -4, i.e.
        // inflow >= 4. Cheapest is exactly 4 units.
        let mut ns = NetworkSimplex::new(2);
        ns.set_supply_type(SupplyType::Leq);
        ns.set_supply(0, 10);
        ns.set_supply(1, -4);
        let a = ns.add_arc_with(0, 1, 0, INF, 3);
        assert_eq!(ns.run(), ProblemType::Optimal);
        assert_eq!(ns.flow(a), 4);
        assert_eq!(ns.total_cost(), 12);
    }
}
