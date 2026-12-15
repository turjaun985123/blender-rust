//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/capacity_scaling.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Minimum-cost flow by capacity scaling: delta phases (factor, default
//! 4) restrict residual arcs to capacity >= delta, successive shortest
//! augmenting paths (Dijkstra + potentials) saturate excesses, delta
//! shrinks until 1. Plain indices, i64 values/costs.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/capacity_scaling.h";
pub const ORIGINAL_LINES: u32 = 1014;
pub const STATUS: &str = "written-partial: traits/SetHeap template customisation and generic Value/Cost types replaced by i64 + binary heap";
use std::cmp::Reverse;
use std::collections::BinaryHeap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType { Infeasible, Optimal, Unbounded }
/// Traits placeholder (original CapacityScalingDefaultTraits).
#[derive(Debug, Clone, Copy, Default)]
pub struct CapacityScalingDefaultTraits { pub heap_factor: i64 }
#[derive(Debug, Clone)]
struct ResArc { to: usize, rev: usize, cap: i64, cost: i64, orig: i32 }
#[derive(Debug, Clone)]
pub struct CapacityScaling {
    n: usize,
    arcs: Vec<(usize, usize)>,
    lower: Vec<i64>,
    upper: Vec<i64>,
    cost: Vec<i64>,
    supply: Vec<i64>,
    flow: Vec<i64>,
    potential: Vec<i64>,
    problem: Option<ProblemType>,
}
impl CapacityScaling {
    pub fn new(node_num: usize, arcs: Vec<(usize, usize)>) -> Self {
        let m = arcs.len();
        Self { n: node_num, arcs, lower: vec![0; m], upper: vec![0; m], cost: vec![0; m],
               supply: vec![0; node_num], flow: vec![0; m], potential: vec![0; node_num], problem: None }
    }
    pub fn lower_map(&mut self, lower: Vec<i64>) { self.lower = lower; }
    pub fn upper_map(&mut self, upper: Vec<i64>) { self.upper = upper; }
    pub fn cost_map(&mut self, cost: Vec<i64>) { self.cost = cost; }
    pub fn supply_map(&mut self, supply: Vec<i64>) { self.supply = supply; }
    pub fn set_lower(&mut self, a: usize, v: i64) { self.lower[a] = v; }
    pub fn set_upper(&mut self, a: usize, v: i64) { self.upper[a] = v; }
    pub fn set_cost(&mut self, a: usize, v: i64) { self.cost[a] = v; }
    pub fn set_supply(&mut self, node: usize, v: i64) { self.supply[node] = v; }
    pub fn check_bound_maps(&self) -> bool {
        self.lower.iter().zip(&self.upper).all(|(l, u)| l <= u)
    }
    pub fn flow(&self, a: usize) -> i64 { self.flow[a] }
    pub fn flow_map(&self) -> Vec<i64> { self.flow.clone() }
    pub fn potential(&self, node: usize) -> i64 { self.potential[node] }
    pub fn potential_map(&self) -> Vec<i64> { self.potential.clone() }
    pub fn total_cost(&self) -> i64 {
        self.flow.iter().zip(&self.cost).map(|(f, c)| f * c).sum()
    }
    pub fn problem_type(&self) -> Option<ProblemType> { self.problem }
    /// Run with scaling factor (original `run(factor=4)`; factor<=1 = no scaling).
    pub fn run(&mut self, factor: i64) -> ProblemType {
        let pt = self.solve(factor.max(1));
        self.problem = Some(pt);
        pt
    }
    fn solve(&mut self, factor: i64) -> ProblemType {
        if !self.check_bound_maps() { return ProblemType::Infeasible; }
        if self.supply.iter().sum::<i64>() != 0 { return ProblemType::Infeasible; }
        // Lower-bound transform: flow = lower + f', adjust supplies.
        let mut supply = self.supply.clone();
        for a in 0..self.arcs.len() {
            let (u, v) = self.arcs[a];
            supply[u] -= self.lower[a];
            supply[v] += self.lower[a];
            self.flow[a] = self.lower[a];
        }
        // Residual network over f' in [0, upper-lower], plus super
        // source/sink for supplies; then check saturation, then cancel
        // negative residual cycles via potentials (SSP from each supply
        // node directly is simpler and exact for integral data).
        let n = self.n;
        let mut graph: Vec<Vec<ResArc>> = (0..n).map(|_| Vec::new()).collect();
        let mut add = |g: &mut Vec<Vec<ResArc>>, u: usize, v: usize, cap: i64, cost: i64, orig: i32| {
            let fwd = ResArc { to: v, rev: g[v].len(), cap, cost, orig };
            let bwd = ResArc { to: u, rev: g[u].len(), cap: 0, cost: -cost, orig: -1 };
            g[u].push(fwd); g[v].push(bwd);
        };
        for a in 0..self.arcs.len() {
            let (u, v) = self.arcs[a];
            add(&mut graph, u, v, self.upper[a] - self.lower[a], self.cost[a], a as i32);
        }
        // Initial potentials: Bellman-Ford (handles negative costs).
        let mut pot = vec![0i64; n];
        for _ in 0..n {
            let mut changed = false;
            for u in 0..n {
                for e in &graph[u] {
                    if e.cap > 0 && pot[e.to] > pot[u] + e.cost {
                        pot[e.to] = pot[u] + e.cost; changed = true;
                    }
                }
            }
            if !changed { break; }
        }
        // Capacity-scaling phases over delta.
        let max_cap = self.upper.iter().zip(&self.lower).map(|(u, l)| u - l).max().unwrap_or(0);
        let mut delta: i64 = 1;
        if factor > 1 {
            while delta.saturating_mul(factor) <= max_cap.max(1) { delta *= factor; }
        }
        let mut excess = supply.clone(); // >0 must send out, <0 must receive
        loop {
            // Augment along shortest paths using arcs with cap >= delta
            // (final phase delta=1 uses all residual arcs).
            loop {
                let s = (0..n).find(|&i| excess[i] > 0);
                let Some(s) = s else { break };
                // Dijkstra from s (ResidualDijkstra).
                let mut dist = vec![i64::MAX; n];
                let mut prev: Vec<Option<(usize, usize)>> = vec![None; n];
                dist[s] = 0;
                let mut heap = BinaryHeap::new();
                heap.push(Reverse((0i64, s)));
                while let Some(Reverse((d, u))) = heap.pop() {
                    if d != dist[u] { continue; }
                    for (ei, e) in graph[u].iter().enumerate() {
                        if e.cap < delta { continue; }
                        let nd = d + e.cost + pot[u] - pot[e.to];
                        if nd < dist[e.to] {
                            dist[e.to] = nd;
                            prev[e.to] = Some((u, ei));
                            heap.push(Reverse((nd, e.to)));
                        }
                    }
                }
                // nearest deficit node
                let mut t: Option<usize> = None;
                for i in 0..n {
                    if excess[i] < 0 && dist[i] != i64::MAX {
                        if t.map_or(true, |bt| dist[i] < dist[bt]) { t = Some(i); }
                    }
                }
                let Some(t) = t else { break };
                for i in 0..n { if dist[i] != i64::MAX { pot[i] += dist[i]; } }
                // bottleneck
                let mut aug = excess[s].min(-excess[t]);
                let mut cur = t;
                while cur != s {
                    let (u, ei) = prev[cur].unwrap();
                    aug = aug.min(graph[u][ei].cap);
                    cur = u;
                }
                if aug <= 0 { break; }
                let mut cur = t;
                while cur != s {
                    let (u, ei) = prev[cur].unwrap();
                    let rev = graph[u][ei].rev;
                    graph[u][ei].cap -= aug;
                    graph[cur][rev].cap += aug;
                    cur = u;
                }
                excess[s] -= aug;
                excess[t] += aug;
            }
            if delta == 1 { break; }
            delta = (delta / factor).max(1);
        }
        if excess.iter().any(|&e| e != 0) { return ProblemType::Infeasible; }
        // Recover flows: f' = (upper-lower) - residual cap of forward arc.
        for u in 0..n {
            for e in &graph[u] {
                if e.orig >= 0 {
                    let a = e.orig as usize;
                    self.flow[a] = self.lower[a] + (self.upper[a] - self.lower[a] - e.cap);
                }
            }
        }
        self.potential = pot;
        ProblemType::Optimal
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_cost_flow() {
        // 0 supplies 10, 2 demands 10; direct cost 5, via 1 cost 1+1.
        let mut cs = CapacityScaling::new(3, vec![(0,2),(0,1),(1,2)]);
        cs.upper_map(vec![10,10,10]);
        cs.cost_map(vec![5,1,1]);
        cs.supply_map(vec![10,0,-10]);
        assert_eq!(cs.run(4), ProblemType::Optimal);
        assert_eq!(cs.total_cost(), 20);
        assert_eq!(cs.flow(0), 0);
    }
    #[test]
    fn infeasible_and_lower() {
        let mut cs = CapacityScaling::new(2, vec![(0,1)]);
        cs.upper_map(vec![3]); cs.cost_map(vec![2]); cs.supply_map(vec![5,-5]);
        assert_eq!(cs.run(4), ProblemType::Infeasible);
        let mut cs2 = CapacityScaling::new(2, vec![(0,1),(1,0)]);
        cs2.lower_map(vec![2,0]); cs2.upper_map(vec![5,5]);
        cs2.cost_map(vec![1,10]); cs2.supply_map(vec![0,0]);
        assert_eq!(cs2.run(1), ProblemType::Optimal);
        assert!(cs2.flow(0) >= 2);
    }
}
