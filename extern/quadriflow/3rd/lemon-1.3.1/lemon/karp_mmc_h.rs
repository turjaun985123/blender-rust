//! Karp's minimum mean cycle algorithm (dynamic programming over walk lengths).
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `karp_mmc.h`. Self-contained on plain arc lists
//! instead of LEMON digraph/cost-map/traits template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/karp_mmc.h";
pub const ORIGINAL_LINES: u32 = 590;
pub const STATUS: &str = "written-partial: LEMON traits/path types and LargeCost integer specialisation; f64 costs";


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

/// LEMON `KarpMmc`: with `d[k][v]` the cheapest k-arc walk ending
/// at v, the minimum cycle mean is
/// `min_v max_{k<n} (d[n][v]-d[k][v])/(n-k)`, evaluated per
/// strongly connected component.
#[derive(Clone, Debug)]
pub struct KarpMmc {
    n: usize, arcs: Vec<CostArc>, tolerance: f64,
    mean: Option<f64>, cycle: Vec<usize>,
}
impl KarpMmc {
    pub fn new(node_num: usize, arcs: Vec<CostArc>) -> Self {
        Self { n: node_num, arcs, tolerance: 1e-9, mean: None, cycle: Vec::new() }
    }
    /// True when a directed cycle exists (and results are set).
    pub fn run(&mut self) -> bool {
        self.mean = None; self.cycle.clear();
        for (comp, inner) in cyclic_components(self.n, &self.arcs) {
            if let Some((mean, cycle)) = Self::solve_component(&inner) {
                if self.mean.map_or(true, |m| mean < m - self.tolerance) {
                    self.mean = Some(mean);
                    self.cycle = cycle.iter().map(|&v| comp[v]).collect();
                }
            }
        }
        self.mean.is_some()
    }
    fn solve_component(arcs: &[CostArc]) -> Option<(f64, Vec<usize>)> {
        let m = arcs.iter().map(|a| a.source.max(a.target)).max()? + 1;
        // d[k][v], pred[k][v] for k = 0..=m.
        let mut d = vec![vec![f64::INFINITY; m]; m + 1];
        let mut pred = vec![vec![usize::MAX; m]; m + 1];
        for v in 0..m { d[0][v] = 0.0; }
        for k in 1..=m {
            for a in arcs {
                let cand = d[k - 1][a.source] + a.cost;
                if cand < d[k][a.target] {
                    d[k][a.target] = cand;
                    pred[k][a.target] = a.source;
                }
            }
        }
        let mut best: Option<(f64, usize)> = None;
        for v in 0..m {
            if !d[m][v].is_finite() { continue; }
            let mut worst = f64::NEG_INFINITY;
            for k in 0..m {
                if d[k][v].is_finite() {
                    worst = worst.max((d[m][v] - d[k][v]) / (m - k) as f64);
                }
            }
            if best.map_or(true, |(b, _)| worst < b) { best = Some((worst, v)); }
        }
        let (mean, mut cur) = best?;
        // Walk predecessors back m steps; a repeated node closes
        // a minimum-mean cycle.
        let mut seq = vec![cur];
        for k in (1..=m).rev() {
            cur = pred[k][cur];
            if cur == usize::MAX { return Some((mean, Vec::new())); }
            seq.push(cur);
        }
        let costs = pair_costs(arcs);
        for i in 0..seq.len() {
            if let Some(j) = (i + 1..seq.len()).find(|&j| seq[j] == seq[i]) {
                // seq runs backwards along arcs; reverse the segment.
                let mut cycle: Vec<usize> = seq[i..j].to_vec();
                cycle.reverse();
                if let Some(actual) = cycle_mean(&costs, &cycle) {
                    return Some((actual, cycle));
                }
            }
        }
        Some((mean, Vec::new()))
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
        // Cycle 0<->1 mean 3; cycle 1->2->1 mean 1.
        let arcs = vec![a(0, 1, 2.0), a(1, 0, 4.0), a(1, 2, 0.0), a(2, 1, 2.0)];
        let mut mmc = KarpMmc::new(3, arcs);
        assert!(mmc.run());
        assert!((mmc.cycle_mean().unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(mmc.cycle_size(), 2);
    }
    #[test]
    fn dag_has_no_cycle() {
        let mut mmc = KarpMmc::new(3, vec![a(0, 1, 1.0), a(1, 2, 1.0)]);
        assert!(!mmc.run());
        assert_eq!(mmc.cycle_mean(), None);
    }
    #[test]
    fn self_loop() {
        let mut mmc = KarpMmc::new(2, vec![a(0, 1, 5.0), a(1, 1, -2.0)]);
        assert!(mmc.run());
        assert_eq!(mmc.cycle_mean(), Some(-2.0));
    }
}
