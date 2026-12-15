//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/cost_scaling.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Minimum-cost flow over plain indices: per-arc lower/upper bounds and
//! costs, per-node supplies (positive = source). Lower bounds are
//! shifted out, the resulting transportation problem is solved by
//! successive shortest augmenting paths (Bellman-Ford, so negative arc
//! costs work), and a negative-cycle polish on the residual network
//! guarantees optimality including beneficial circulations. Node
//! potentials (dual solution) are recovered from residual distances.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/cost_scaling.h";
pub const ORIGINAL_LINES: u32 = 1607;
pub const STATUS: &str =
    "written-partial: epsilon-scaling push/relabel/augment internals and traits template machinery replaced by successive shortest paths plus negative-cycle polish (same optimum; Method/factor accepted)";

/// Capacity treated as infinite.
pub const INF: i64 = i64::MAX / 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemType {
    Infeasible,
    Optimal,
    Unbounded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Push,
    Augment,
    PartialAugment,
}

/// Static vector map view (LEMON's internal `StaticVectorMap`).
#[derive(Clone, Copy, Debug)]
pub struct StaticVectorMap<'a, V> {
    values: &'a [V],
}
impl<'a, V> StaticVectorMap<'a, V> {
    pub fn new(values: &'a [V]) -> Self {
        Self { values }
    }
    pub fn get(&self, key: usize) -> Option<&'a V> {
        self.values.get(key)
    }
}

/// Default-traits analogue: value/cost types are `i64`, large cost `i128`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CostScalingDefaultTraits;
impl CostScalingDefaultTraits {
    pub fn large_cost(cost: i64, flow: i64) -> i128 {
        cost as i128 * flow as i128
    }
}

#[derive(Clone, Debug)]
struct ResidualEdge {
    to: usize,
    rev: usize,
    cap: i64,
    cost: i64,
    arc: Option<usize>, // original arc index for forward edges
}

#[derive(Clone, Debug)]
pub struct CostScaling {
    n: usize,
    arcs: Vec<(usize, usize)>,
    lower: Vec<i64>,
    upper: Vec<i64>,
    cost: Vec<i64>,
    supply: Vec<i64>,
    flow: Vec<i64>,
    potential: Vec<i64>,
    method: Method,
    factor: i64,
}
impl CostScaling {
    pub fn new(n: usize, arcs: Vec<(usize, usize)>) -> Self {
        let m = arcs.len();
        Self {
            n,
            arcs,
            lower: vec![0; m],
            upper: vec![INF; m],
            cost: vec![0; m],
            supply: vec![0; n],
            flow: vec![0; m],
            potential: vec![0; n],
            method: Method::PartialAugment,
            factor: 16,
        }
    }
    pub fn lower_map(&mut self, lower: &[i64]) -> &mut Self {
        self.lower.copy_from_slice(&lower[..self.arcs.len().min(lower.len())]);
        self
    }
    pub fn upper_map(&mut self, upper: &[i64]) -> &mut Self {
        self.upper.copy_from_slice(&upper[..self.arcs.len().min(upper.len())]);
        self
    }
    pub fn cost_map(&mut self, cost: &[i64]) -> &mut Self {
        self.cost.copy_from_slice(&cost[..self.arcs.len().min(cost.len())]);
        self
    }
    pub fn supply_map(&mut self, supply: &[i64]) -> &mut Self {
        self.supply.copy_from_slice(&supply[..self.n.min(supply.len())]);
        self
    }
    /// Single source/sink supply of `amount`.
    pub fn st_supply(&mut self, s: usize, t: usize, amount: i64) -> &mut Self {
        self.supply.iter_mut().for_each(|x| *x = 0);
        if s < self.n {
            self.supply[s] = amount;
        }
        if t < self.n {
            self.supply[t] = -amount;
        }
        self
    }
    pub fn reset_params(&mut self) {
        self.method = Method::PartialAugment;
        self.factor = 16;
    }
    pub fn reset(&mut self) {
        self.flow.iter_mut().for_each(|x| *x = 0);
        self.potential.iter_mut().for_each(|x| *x = 0);
        self.reset_params();
    }
    pub fn flow(&self, arc: usize) -> i64 {
        self.flow.get(arc).copied().unwrap_or(0)
    }
    pub fn flow_map(&self) -> &[i64] {
        &self.flow
    }
    pub fn potential(&self, node: usize) -> i64 {
        self.potential.get(node).copied().unwrap_or(0)
    }
    pub fn potential_map(&self) -> &[i64] {
        &self.potential
    }
    pub fn total_cost(&self) -> i128 {
        self.flow
            .iter()
            .zip(&self.cost)
            .map(|(&f, &c)| f as i128 * c as i128)
            .sum()
    }

    pub fn run(&mut self) -> ProblemType {
        self.run_with(Method::PartialAugment, 16)
    }
    pub fn run_with(&mut self, method: Method, factor: i64) -> ProblemType {
        self.method = method;
        self.factor = factor.max(1);
        self.solve()
    }

    fn solve(&mut self) -> ProblemType {
        let (n, m) = (self.n, self.arcs.len());
        if self.arcs.iter().any(|&(u, v)| u >= n || v >= n) {
            return ProblemType::Infeasible;
        }
        if (0..m).any(|i| self.lower[i] > self.upper[i]) {
            return ProblemType::Infeasible;
        }
        // LEMON's unbounded rule: negative cost, infinite upper bound.
        if (0..m).any(|i| self.cost[i] < 0 && self.upper[i] >= INF) {
            return ProblemType::Unbounded;
        }
        if self.supply.iter().sum::<i64>() != 0 {
            return ProblemType::Infeasible;
        }
        // Shift out lower bounds: g = f - lower must realise demand d.
        let mut demand = self.supply.clone();
        for (i, &(u, v)) in self.arcs.iter().enumerate() {
            demand[u] -= self.lower[i];
            demand[v] += self.lower[i];
        }
        let (ss, tt) = (n, n + 1);
        let mut graph: Vec<Vec<ResidualEdge>> = vec![Vec::new(); n + 2];
        fn add_edge(
            graph: &mut [Vec<ResidualEdge>],
            u: usize,
            v: usize,
            cap: i64,
            cost: i64,
            arc: Option<usize>,
        ) {
            let fwd = ResidualEdge {
                to: v,
                rev: graph[v].len(),
                cap,
                cost,
                arc,
            };
            let bwd = ResidualEdge {
                to: u,
                rev: graph[u].len(),
                cap: 0,
                cost: -cost,
                arc: None,
            };
            graph[u].push(fwd);
            graph[v].push(bwd);
        }
        for (i, &(u, v)) in self.arcs.iter().enumerate() {
            add_edge(&mut graph, u, v, self.upper[i] - self.lower[i], self.cost[i], Some(i));
        }
        let mut needed = 0i64;
        for v in 0..n {
            if demand[v] > 0 {
                add_edge(&mut graph, ss, v, demand[v], 0, None);
                needed += demand[v];
            } else if demand[v] < 0 {
                add_edge(&mut graph, v, tt, -demand[v], 0, None);
            }
        }
        // Successive shortest paths (Bellman-Ford each round).
        let mut sent = 0i64;
        loop {
            let mut dist = vec![i64::MAX; n + 2];
            let mut prev: Vec<Option<(usize, usize)>> = vec![None; n + 2];
            dist[ss] = 0;
            for _ in 0..n + 2 {
                let mut changed = false;
                for u in 0..n + 2 {
                    if dist[u] == i64::MAX {
                        continue;
                    }
                    for (ei, e) in graph[u].iter().enumerate() {
                        if e.cap > 0 && dist[u] + e.cost < dist[e.to] {
                            dist[e.to] = dist[u] + e.cost;
                            prev[e.to] = Some((u, ei));
                            changed = true;
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
            if dist[tt] == i64::MAX {
                break;
            }
            let mut bottleneck = i64::MAX;
            let mut cur = tt;
            while cur != ss {
                let (u, ei) = prev[cur].expect("path");
                bottleneck = bottleneck.min(graph[u][ei].cap);
                cur = u;
            }
            let mut cur = tt;
            while cur != ss {
                let (u, ei) = prev[cur].expect("path");
                graph[u][ei].cap -= bottleneck;
                let (to, rev) = (graph[u][ei].to, graph[u][ei].rev);
                graph[to][rev].cap += bottleneck;
                cur = u;
            }
            sent += bottleneck;
        }
        if sent < needed {
            return ProblemType::Infeasible;
        }
        // Recover g from residual capacities, then f = lower + g.
        self.flow = self.lower.clone();
        for u in 0..n {
            for e in &graph[u] {
                if let Some(i) = e.arc {
                    let used = (self.upper[i] - self.lower[i]) - e.cap;
                    self.flow[i] = self.lower[i] + used;
                }
            }
        }
        // Negative-cycle polish on the original residual network.
        match self.cancel_negative_cycles() {
            ProblemType::Optimal => {}
            other => return other,
        }
        self.compute_potentials();
        ProblemType::Optimal
    }

    fn residual_arcs(&self) -> Vec<(usize, usize, i64, i64, usize, bool)> {
        // (from, to, cap, cost, arc, forward)
        let mut out = Vec::new();
        for (i, &(u, v)) in self.arcs.iter().enumerate() {
            if self.upper[i] > self.flow[i] {
                out.push((u, v, self.upper[i] - self.flow[i], self.cost[i], i, true));
            }
            if self.flow[i] > self.lower[i] {
                out.push((v, u, self.flow[i] - self.lower[i], -self.cost[i], i, false));
            }
        }
        out
    }

    fn cancel_negative_cycles(&mut self) -> ProblemType {
        loop {
            let residual = self.residual_arcs();
            let mut dist = vec![0i64; self.n];
            let mut prev: Vec<Option<usize>> = vec![None; self.n];
            let mut last = None;
            for _ in 0..self.n {
                last = None;
                for (ri, &(u, v, _, c, _, _)) in residual.iter().enumerate() {
                    if dist[u] + c < dist[v] {
                        dist[v] = dist[u] + c;
                        prev[v] = Some(ri);
                        last = Some(v);
                    }
                }
            }
            let Some(mut node) = last else {
                return ProblemType::Optimal;
            };
            // Walk into the cycle, then collect it.
            for _ in 0..self.n {
                node = residual[prev[node].expect("cycle")].0;
            }
            let mut cycle = Vec::new();
            let mut cur = node;
            loop {
                let ri = prev[cur].expect("cycle");
                cycle.push(ri);
                cur = residual[ri].0;
                if cur == node {
                    break;
                }
            }
            let bottleneck = cycle.iter().map(|&ri| residual[ri].2).min().unwrap_or(0);
            if bottleneck >= INF {
                return ProblemType::Unbounded;
            }
            if bottleneck <= 0 {
                return ProblemType::Optimal;
            }
            for &ri in &cycle {
                let (_, _, _, _, arc, forward) = residual[ri];
                if forward {
                    self.flow[arc] += bottleneck;
                } else {
                    self.flow[arc] -= bottleneck;
                }
            }
        }
    }

    fn compute_potentials(&mut self) {
        let residual = self.residual_arcs();
        let mut dist = vec![0i64; self.n];
        for _ in 0..self.n {
            let mut changed = false;
            for &(u, v, _, c, _, _) in &residual {
                if dist[u] + c < dist[v] {
                    dist[v] = dist[u] + c;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.potential = dist;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_cost_flow() {
        let mut cs = CostScaling::new(3, vec![(0, 1), (1, 2), (0, 2)]);
        cs.upper_map(&[10, 10, 10]).cost_map(&[1, 1, 5]);
        cs.st_supply(0, 2, 10);
        assert_eq!(cs.run(), ProblemType::Optimal);
        assert_eq!(cs.total_cost(), 20);
        assert_eq!(cs.flow(2), 0);
    }
    #[test]
    fn lower_bounds_and_circulation() {
        // Forced flow on arc 0; negative cycle 0->1->2->0 is exploited.
        let mut cs = CostScaling::new(3, vec![(0, 1), (1, 2), (2, 0)]);
        cs.lower_map(&[2, 0, 0])
            .upper_map(&[5, 5, 5])
            .cost_map(&[-1, -1, -1]);
        assert_eq!(cs.run(), ProblemType::Optimal);
        assert_eq!(cs.flow_map(), &[5, 5, 5]);
        assert_eq!(cs.total_cost(), -15);
    }
    #[test]
    fn infeasible_and_unbounded() {
        let mut cs = CostScaling::new(2, vec![(0, 1)]);
        cs.upper_map(&[3]).cost_map(&[1]);
        cs.st_supply(0, 1, 10);
        assert_eq!(cs.run(), ProblemType::Infeasible);
        let mut cs = CostScaling::new(2, vec![(0, 1)]);
        cs.cost_map(&[-1]);
        assert_eq!(cs.run(), ProblemType::Unbounded);
    }
}
