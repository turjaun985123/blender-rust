//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/cycle_canceling.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Cycle-canceling minimum-cost flow over plain indices: a feasible
//! flow is built first (lower bounds shifted out, supplies routed by
//! max-flow augmentation), then negative residual cycles are canceled
//! until none remain, which certifies optimality. The three LEMON
//! methods differ in cycle choice: simple Bellman-Ford detection,
//! minimum-mean selection among detected cycles, and cancel-and-
//! tighten (potentials recomputed each round, tight cycles canceled).

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/cycle_canceling.h";
pub const ORIGINAL_LINES: u32 = 1230;
pub const STATUS: &str =
    "written-partial: cancel-and-tighten epsilon-tightening and traits template machinery approximated by potential recomputation; minimum-mean cycle chosen among Bellman-Ford-detected cycles";

pub const INF: i64 = i64::MAX / 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemType {
    Infeasible,
    Optimal,
    Unbounded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    SimpleCycleCanceling,
    MinimumMeanCycleCanceling,
    CancelAndTighten,
}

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

/// Residual arc: (from, to, capacity, cost, original arc, forward).
type ResidualArc = (usize, usize, i64, i64, usize, bool);

#[derive(Clone, Debug)]
pub struct CycleCanceling {
    n: usize,
    arcs: Vec<(usize, usize)>,
    lower: Vec<i64>,
    upper: Vec<i64>,
    cost: Vec<i64>,
    supply: Vec<i64>,
    flow: Vec<i64>,
    potential: Vec<i64>,
    /// Number of cycle augmentations performed by the last run.
    pub cycles_canceled: usize,
}
impl CycleCanceling {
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
            cycles_canceled: 0,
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
    pub fn reset_params(&mut self) {}
    pub fn reset(&mut self) {
        self.flow.iter_mut().for_each(|x| *x = 0);
        self.potential.iter_mut().for_each(|x| *x = 0);
        self.cycles_canceled = 0;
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
        self.run_with(Method::CancelAndTighten)
    }
    pub fn run_with(&mut self, method: Method) -> ProblemType {
        self.cycles_canceled = 0;
        match self.initial_feasible_flow() {
            ProblemType::Optimal => {}
            other => return other,
        }
        loop {
            let residual = self.residual_arcs();
            let cycle = match method {
                Method::MinimumMeanCycleCanceling => {
                    self.min_mean_negative_cycle(&residual)
                }
                Method::SimpleCycleCanceling | Method::CancelAndTighten => {
                    if method == Method::CancelAndTighten {
                        self.compute_potentials(&residual);
                    }
                    find_negative_cycle(self.n, &residual, None)
                }
            };
            let Some(cycle) = cycle else {
                break;
            };
            let bottleneck = cycle.iter().map(|&ri| residual[ri].2).min().unwrap_or(0);
            if bottleneck >= INF {
                return ProblemType::Unbounded;
            }
            if bottleneck <= 0 {
                break;
            }
            for &ri in &cycle {
                let (_, _, _, _, arc, forward) = residual[ri];
                if forward {
                    self.flow[arc] += bottleneck;
                } else {
                    self.flow[arc] -= bottleneck;
                }
            }
            self.cycles_canceled += 1;
        }
        let residual = self.residual_arcs();
        self.compute_potentials(&residual);
        ProblemType::Optimal
    }

    fn initial_feasible_flow(&mut self) -> ProblemType {
        let (n, m) = (self.n, self.arcs.len());
        if self.arcs.iter().any(|&(u, v)| u >= n || v >= n) {
            return ProblemType::Infeasible;
        }
        if (0..m).any(|i| self.lower[i] > self.upper[i]) {
            return ProblemType::Infeasible;
        }
        if (0..m).any(|i| self.cost[i] < 0 && self.upper[i] >= INF) {
            return ProblemType::Unbounded;
        }
        if self.supply.iter().sum::<i64>() != 0 {
            return ProblemType::Infeasible;
        }
        let mut demand = self.supply.clone();
        for (i, &(u, v)) in self.arcs.iter().enumerate() {
            demand[u] -= self.lower[i];
            demand[v] += self.lower[i];
        }
        // Max-flow routing of demand over shifted arcs (cost-blind).
        // Residual edges: (to, rev, cap, arc).
        let (ss, tt) = (n, n + 1);
        let mut graph: Vec<Vec<(usize, usize, i64, Option<usize>)>> =
            vec![Vec::new(); n + 2];
        fn add(
            graph: &mut [Vec<(usize, usize, i64, Option<usize>)>],
            u: usize,
            v: usize,
            cap: i64,
            arc: Option<usize>,
        ) {
            let fwd = (v, graph[v].len(), cap, arc);
            let bwd = (u, graph[u].len(), 0, None);
            graph[u].push(fwd);
            graph[v].push(bwd);
        }
        for (i, &(u, v)) in self.arcs.iter().enumerate() {
            add(&mut graph, u, v, self.upper[i] - self.lower[i], Some(i));
        }
        let mut needed = 0i64;
        for v in 0..n {
            if demand[v] > 0 {
                add(&mut graph, ss, v, demand[v], None);
                needed += demand[v];
            } else if demand[v] < 0 {
                add(&mut graph, v, tt, -demand[v], None);
            }
        }
        let mut sent = 0i64;
        loop {
            // BFS augmenting path.
            let mut prev: Vec<Option<(usize, usize)>> = vec![None; n + 2];
            let mut queue = std::collections::VecDeque::from([ss]);
            prev[ss] = Some((ss, usize::MAX));
            while let Some(u) = queue.pop_front() {
                for (ei, &(to, _, cap, _)) in graph[u].iter().enumerate() {
                    if cap > 0 && prev[to].is_none() {
                        prev[to] = Some((u, ei));
                        queue.push_back(to);
                    }
                }
            }
            if prev[tt].is_none() {
                break;
            }
            let mut bottleneck = i64::MAX;
            let mut cur = tt;
            while cur != ss {
                let (u, ei) = prev[cur].expect("path");
                bottleneck = bottleneck.min(graph[u][ei].2);
                cur = u;
            }
            let mut cur = tt;
            while cur != ss {
                let (u, ei) = prev[cur].expect("path");
                graph[u][ei].2 -= bottleneck;
                let (to, rev) = (graph[u][ei].0, graph[u][ei].1);
                graph[to][rev].2 += bottleneck;
                cur = u;
            }
            sent += bottleneck;
        }
        if sent < needed {
            return ProblemType::Infeasible;
        }
        self.flow = self.lower.clone();
        for u in 0..n {
            for &(_, _, cap, arc) in &graph[u] {
                if let Some(i) = arc {
                    self.flow[i] =
                        self.lower[i] + (self.upper[i] - self.lower[i]) - cap;
                }
            }
        }
        ProblemType::Optimal
    }

    fn residual_arcs(&self) -> Vec<ResidualArc> {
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

    fn min_mean_negative_cycle(&self, residual: &[ResidualArc]) -> Option<Vec<usize>> {
        let mut best: Option<(i128, usize, Vec<usize>)> = None; // (total, len, cycle)
        for seed in 0..self.n {
            if let Some(cycle) = find_negative_cycle(self.n, residual, Some(seed)) {
                let total: i128 =
                    cycle.iter().map(|&ri| residual[ri].3 as i128).sum();
                if total >= 0 {
                    continue;
                }
                let better = match &best {
                    None => true,
                    Some((bt, bl, _)) => {
                        total * (*bl as i128) < *bt * (cycle.len() as i128)
                    }
                };
                if better {
                    best = Some((total, cycle.len(), cycle));
                }
            }
        }
        best.map(|(_, _, c)| c)
    }

    fn compute_potentials(&mut self, residual: &[ResidualArc]) {
        let mut dist = vec![0i64; self.n];
        for _ in 0..self.n {
            let mut changed = false;
            for &(u, v, _, c, _, _) in residual {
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

/// Bellman-Ford negative-cycle detection. With `seed`, distances start
/// at 0 there and infinity elsewhere (only cycles reachable from the
/// seed are found); without, a virtual source reaches everything.
fn find_negative_cycle(
    n: usize,
    residual: &[ResidualArc],
    seed: Option<usize>,
) -> Option<Vec<usize>> {
    if n == 0 {
        return None;
    }
    let mut dist = match seed {
        Some(s) => {
            let mut d = vec![i64::MAX / 4; n];
            d[s] = 0;
            d
        }
        None => vec![0; n],
    };
    let mut prev: Vec<Option<usize>> = vec![None; n];
    let mut last = None;
    for _ in 0..n {
        last = None;
        for (ri, &(u, v, _, c, _, _)) in residual.iter().enumerate() {
            if dist[u] < i64::MAX / 8 && dist[u] + c < dist[v] {
                dist[v] = dist[u] + c;
                prev[v] = Some(ri);
                last = Some(v);
            }
        }
    }
    let mut node = last?;
    for _ in 0..n {
        node = residual[prev[node]?].0;
    }
    let mut cycle = Vec::new();
    let mut cur = node;
    loop {
        let ri = prev[cur]?;
        cycle.push(ri);
        cur = residual[ri].0;
        if cur == node {
            break;
        }
        if cycle.len() > n + residual.len() {
            return None;
        }
    }
    Some(cycle)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_methods_reach_optimum() {
        for method in [
            Method::SimpleCycleCanceling,
            Method::MinimumMeanCycleCanceling,
            Method::CancelAndTighten,
        ] {
            let mut cc =
                CycleCanceling::new(3, vec![(0, 1), (1, 2), (0, 2)]);
            cc.upper_map(&[10, 10, 10]).cost_map(&[1, 1, 5]);
            cc.st_supply(0, 2, 10);
            assert_eq!(cc.run_with(method), ProblemType::Optimal);
            assert_eq!(cc.total_cost(), 20);
        }
    }
    #[test]
    fn negative_circulation_and_infeasible() {
        let mut cc = CycleCanceling::new(3, vec![(0, 1), (1, 2), (2, 0)]);
        cc.upper_map(&[5, 5, 5]).cost_map(&[-1, -1, -1]);
        assert_eq!(cc.run(), ProblemType::Optimal);
        assert_eq!(cc.flow_map(), &[5, 5, 5]);
        let mut cc = CycleCanceling::new(2, vec![(0, 1)]);
        cc.upper_map(&[3]).cost_map(&[1]);
        cc.st_supply(0, 1, 10);
        assert_eq!(cc.run(), ProblemType::Infeasible);
    }
}
