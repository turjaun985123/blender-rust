//! Hartmann-Orlin minimum mean cycle problem, solved by parametric search with negative-cycle detection.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `hartmann_orlin_mmc.h`. Self-contained on plain arc lists
//! instead of LEMON digraph/cost-map/traits template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/hartmann_orlin_mmc.h";
pub const ORIGINAL_LINES: u32 = 654;
pub const STATUS: &str = "written-partial: LEMON traits/path types, LargeCost integer specialisation, and the original round-based refinement (parametric search used instead)";


/// One directed arc with a cost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CostArc { pub source: usize, pub target: usize, pub cost: f64 }
impl CostArc {
    pub fn new(source: usize, target: usize, cost: f64) -> Self {
        Self { source, target, cost }
    }
}

/// Strongly connected components (Kosaraju), each sorted.
fn strongly_connected_components(n: usize, arcs: &[CostArc]) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    let mut radj = vec![Vec::new(); n];
    for a in arcs {
        if a.source < n && a.target < n {
            adj[a.source].push(a.target);
            radj[a.target].push(a.source);
        }
    }
    let mut seen = vec![false; n];
    let mut order = Vec::new();
    for start in 0..n {
        if seen[start] { continue; }
        let mut stack = vec![(start, 0usize)];
        seen[start] = true;
        while let Some(&(u, i)) = stack.last() {
            if i < adj[u].len() {
                let v = adj[u][i];
                stack.last_mut().unwrap().1 += 1;
                if !seen[v] { seen[v] = true; stack.push((v, 0)); }
            } else {
                order.push(u);
                stack.pop();
            }
        }
    }
    let mut comp_id = vec![usize::MAX; n];
    let mut comps: Vec<Vec<usize>> = Vec::new();
    for &start in order.iter().rev() {
        if comp_id[start] != usize::MAX { continue; }
        let id = comps.len();
        let mut comp = Vec::new();
        let mut stack = vec![start];
        comp_id[start] = id;
        while let Some(u) = stack.pop() {
            comp.push(u);
            for &v in &radj[u] {
                if comp_id[v] == usize::MAX { comp_id[v] = id; stack.push(v); }
            }
        }
        comp.sort_unstable();
        comps.push(comp);
    }
    comps
}

/// Components that can contain a directed cycle, with their arcs
/// remapped to `0..m` plus the original node ids.
fn cyclic_components(n: usize, arcs: &[CostArc])
    -> Vec<(Vec<usize>, Vec<CostArc>)>
{
    let mut out = Vec::new();
    for comp in strongly_connected_components(n, arcs) {
        let self_loop = comp.len() == 1
            && arcs.iter().any(|a| a.source == comp[0] && a.target == comp[0]);
        if comp.len() < 2 && !self_loop { continue; }
        let mut index = vec![usize::MAX; n];
        for (i, &v) in comp.iter().enumerate() { index[v] = i; }
        let inner: Vec<CostArc> = arcs.iter()
            .filter(|a| a.source < n && a.target < n
                && index[a.source] != usize::MAX && index[a.target] != usize::MAX)
            .map(|a| CostArc::new(index[a.source], index[a.target], a.cost))
            .collect();
        out.push((comp, inner));
    }
    out
}

/// Cheapest arc cost for each ordered pair.
fn pair_costs(arcs: &[CostArc]) -> std::collections::HashMap<(usize, usize), f64> {
    let mut map = std::collections::HashMap::new();
    for a in arcs {
        let e = map.entry((a.source, a.target)).or_insert(f64::INFINITY);
        *e = e.min(a.cost);
    }
    map
}

/// Mean cost of a node cycle (last node links back to first).
fn cycle_mean(costs: &std::collections::HashMap<(usize, usize), f64>,
              cycle: &[usize]) -> Option<f64> {
    if cycle.is_empty() { return None; }
    let mut total = 0.0;
    for i in 0..cycle.len() {
        total += costs.get(&(cycle[i], cycle[(i + 1) % cycle.len()]))?;
    }
    Some(total / cycle.len() as f64)
}

/// Minimum mean cycle via parametric search: a cycle of mean
/// below `lambda` exists iff shifting every arc cost by `-lambda`
/// creates a negative cycle (Bellman-Ford). Binary-searching
/// `lambda` between the min and max arc costs converges to the
/// minimum mean; the final negative cycle is reported with its
/// exact mean. Run per strongly connected component.
#[derive(Clone, Debug)]
pub struct HartmannOrlinMmc {
    n: usize, arcs: Vec<CostArc>, tolerance: f64,
    mean: Option<f64>, cycle: Vec<usize>,
}
impl HartmannOrlinMmc {
    pub fn new(node_num: usize, arcs: Vec<CostArc>) -> Self {
        Self { n: node_num, arcs, tolerance: 1e-9, mean: None, cycle: Vec::new() }
    }
    pub fn run(&mut self) -> bool {
        self.mean = None; self.cycle.clear();
        for (comp, inner) in cyclic_components(self.n, &self.arcs) {
            if let Some((mean, cycle)) = self.solve_component(&inner) {
                if self.mean.map_or(true, |m| mean < m - self.tolerance) {
                    self.mean = Some(mean);
                    self.cycle = cycle.iter().map(|&v| comp[v]).collect();
                }
            }
        }
        self.mean.is_some()
    }
    /// A negative cycle under costs `cost - lambda`, if one exists.
    fn negative_cycle(m: usize, arcs: &[CostArc], lambda: f64) -> Option<Vec<usize>> {
        let mut dist = vec![0.0f64; m];
        let mut pred = vec![usize::MAX; m];
        let mut touched = usize::MAX;
        for _ in 0..m {
            touched = usize::MAX;
            for a in arcs {
                let cand = dist[a.source] + a.cost - lambda;
                if cand < dist[a.target] - 1e-12 {
                    dist[a.target] = cand;
                    pred[a.target] = a.source;
                    touched = a.target;
                }
            }
        }
        if touched == usize::MAX { return None; }
        // Step into the cycle, then collect it.
        let mut cur = touched;
        for _ in 0..m { cur = pred[cur]; if cur == usize::MAX { return None; } }
        let mut cycle = vec![cur];
        let mut next = pred[cur];
        while next != cur && next != usize::MAX {
            cycle.push(next);
            next = pred[next];
        }
        cycle.reverse(); // predecessor order -> arc order
        Some(cycle)
    }
    fn solve_component(&self, arcs: &[CostArc]) -> Option<(f64, Vec<usize>)> {
        let m = arcs.iter().map(|a| a.source.max(a.target)).max()? + 1;
        let mut lo = arcs.iter().map(|a| a.cost).fold(f64::INFINITY, f64::min);
        let mut hi = arcs.iter().map(|a| a.cost).fold(f64::NEG_INFINITY, f64::max);
        let costs = pair_costs(arcs);
        // Invariant: no cycle mean < lo is missed; a cycle with
        // mean <= hi always exists in a cyclic component.
        let mut best: Option<(f64, Vec<usize>)> = None;
        for _ in 0..200 {
            if hi - lo <= self.tolerance.max(1e-12) { break; }
            let mid = (lo + hi) / 2.0;
            match Self::negative_cycle(m, arcs, mid) {
                Some(cycle) => {
                    if let Some(actual) = cycle_mean(&costs, &cycle) {
                        hi = actual;
                        if best.as_ref().map_or(true, |(b, _)| actual < *b) {
                            best = Some((actual, cycle));
                        }
                    } else { hi = mid; }
                }
                None => lo = mid,
            }
        }
        if best.is_none() {
            // Mean equals an arc-cost bound (e.g. uniform costs):
            // any cycle at lambda = hi + epsilon is minimum.
            let cycle = Self::negative_cycle(m, arcs, hi + 1e-7)?;
            let actual = cycle_mean(&costs, &cycle)?;
            best = Some((actual, cycle));
        }
        best
    }

    pub fn cycle_mean(&self) -> Option<f64> { self.mean }
    /// Cycle nodes in arc order (last links back to first).
    pub fn cycle_nodes(&self) -> &[usize] { &self.cycle }
    pub fn cycle_size(&self) -> usize { self.cycle.len() }
    pub fn cycle_cost(&self) -> Option<f64> {
        self.mean.map(|m| m * self.cycle.len() as f64)
    }
    pub fn set_tolerance(&mut self, tol: f64) { self.tolerance = tol; }
    pub fn tolerance(&self) -> f64 { self.tolerance }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn a(s: usize, t: usize, c: f64) -> CostArc { CostArc::new(s, t, c) }
    #[test]
    fn two_cycles_picks_smaller_mean() {
        let arcs = vec![a(0, 1, 2.0), a(1, 0, 4.0), a(1, 2, 0.0), a(2, 1, 2.0)];
        let mut mmc = HartmannOrlinMmc::new(3, arcs);
        assert!(mmc.run());
        assert!((mmc.cycle_mean().unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(mmc.cycle_size(), 2);
    }
    #[test]
    fn uniform_costs_and_dag() {
        let mut mmc = HartmannOrlinMmc::new(2, vec![a(0, 1, 3.0), a(1, 0, 3.0)]);
        assert!(mmc.run());
        assert!((mmc.cycle_mean().unwrap() - 3.0).abs() < 1e-6);
        let mut dag = HartmannOrlinMmc::new(2, vec![a(0, 1, 1.0)]);
        assert!(!dag.run());
    }
}
