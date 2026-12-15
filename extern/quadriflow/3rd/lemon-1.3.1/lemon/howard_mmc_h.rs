//! Howard's policy-iteration minimum mean cycle algorithm.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `howard_mmc.h`. Self-contained on plain arc lists
//! instead of LEMON digraph/cost-map/traits template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/howard_mmc.h";
pub const ORIGINAL_LINES: u32 = 651;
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

/// LEMON `TerminationCause`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TerminationCause { NoCycle, Optimal, IterationLimit }

/// Howard's algorithm: keep a policy (one outgoing arc per node),
/// evaluate its cycle mean and node potentials, then switch any
/// node to an arc with negative reduced cost; repeat until no
/// switch improves. Run per strongly connected component.
#[derive(Clone, Debug)]
pub struct HowardMmc {
    n: usize, arcs: Vec<CostArc>, tolerance: f64,
    mean: Option<f64>, cycle: Vec<usize>,
    iteration_limit: usize, cause: TerminationCause,
}
impl HowardMmc {
    pub fn new(node_num: usize, arcs: Vec<CostArc>) -> Self {
        Self { n: node_num, arcs, tolerance: 1e-9, mean: None,
               cycle: Vec::new(), iteration_limit: 10_000,
               cause: TerminationCause::NoCycle }
    }
    pub fn set_iteration_limit(&mut self, limit: usize) { self.iteration_limit = limit; }
    pub fn termination_cause(&self) -> TerminationCause { self.cause }
    pub fn run(&mut self) -> bool {
        self.mean = None; self.cycle.clear();
        self.cause = TerminationCause::NoCycle;
        for (comp, inner) in cyclic_components(self.n, &self.arcs) {
            if let Some((mean, cycle, optimal)) = self.solve_component(&inner) {
                if self.mean.map_or(true, |m| mean < m - self.tolerance) {
                    self.mean = Some(mean);
                    self.cycle = cycle.iter().map(|&v| comp[v]).collect();
                    self.cause = if optimal { TerminationCause::Optimal }
                        else { TerminationCause::IterationLimit };
                }
            }
        }
        self.mean.is_some()
    }
    fn solve_component(&self, arcs: &[CostArc]) -> Option<(f64, Vec<usize>, bool)> {
        let m = arcs.iter().map(|a| a.source.max(a.target)).max()? + 1;
        let mut out: Vec<Vec<CostArc>> = vec![Vec::new(); m];
        for &a in arcs { out[a.source].push(a); }
        if out.iter().any(|v| v.is_empty()) { return None; }
        // Initial policy: cheapest outgoing arc per node.
        let mut policy: Vec<CostArc> = out.iter()
            .map(|v| *v.iter().min_by(|a, b| a.cost.total_cmp(&b.cost)).unwrap())
            .collect();
        let costs = pair_costs(arcs);
        let mut best: Option<(f64, Vec<usize>)> = None;
        for _ in 0..self.iteration_limit {
            // Find the policy cycle reachable from node 0's basin:
            // in a strongly connected component the functional
            // graph may hold several cycles; evaluate each and
            // keep the smallest mean, improving against its own
            // potentials. (One cycle remains at optimality.)
            let cycles = Self::policy_cycles(&policy);
            let mut improved = false;
            for cycle in &cycles {
                let mu = cycle_mean(&costs, cycle)?;
                if best.as_ref().map_or(true, |(b, _)| mu < *b) {
                    best = Some((mu, cycle.clone()));
                }
                // Potentials: pi on the cycle from cumulative
                // (cost - mu), extended backwards along policy
                // trees feeding this cycle.
                let mut pi = vec![f64::NAN; m];
                let mut acc = 0.0;
                for i in 0..cycle.len() {
                    pi[cycle[i]] = acc;
                    let a = policy[cycle[i]];
                    acc += a.cost - mu;
                }
                loop {
                    let mut changed = false;
                    for u in 0..m {
                        if pi[u].is_nan() && !pi[policy[u].target].is_nan() {
                            pi[u] = policy[u].cost - mu + pi[policy[u].target];
                            changed = true;
                        }
                    }
                    if !changed { break; }
                }
                // Improvement step over nodes with potentials.
                for u in 0..m {
                    if pi[u].is_nan() { continue; }
                    for &a in &out[u] {
                        if pi[a.target].is_nan() { continue; }
                        if a.cost - mu + pi[a.target] < pi[u] - self.tolerance {
                            policy[u] = a;
                            improved = true;
                            break;
                        }
                    }
                }
            }
            if !improved {
                let (mean, cycle) = best?;
                return Some((mean, cycle, true));
            }
        }
        best.map(|(mean, cycle)| (mean, cycle, false))
    }
    /// All cycles of the functional graph defined by `policy`.
    fn policy_cycles(policy: &[CostArc]) -> Vec<Vec<usize>> {
        let m = policy.len();
        let mut state = vec![0u8; m]; // 0 unseen, 1 done
        let mut cycles = Vec::new();
        for start in 0..m {
            if state[start] == 1 { continue; }
            let mut path = Vec::new();
            let mut pos = std::collections::HashMap::new();
            let mut cur = start;
            while state[cur] == 0 && !pos.contains_key(&cur) {
                pos.insert(cur, path.len());
                path.push(cur);
                cur = policy[cur].target;
            }
            if let Some(&i) = pos.get(&cur) {
                cycles.push(path[i..].to_vec());
            }
            for v in path { state[v] = 1; }
        }
        cycles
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
        let mut mmc = HowardMmc::new(3, arcs);
        assert!(mmc.run());
        assert!((mmc.cycle_mean().unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(mmc.termination_cause(), TerminationCause::Optimal);
    }
    #[test]
    fn dag_has_no_cycle() {
        let mut mmc = HowardMmc::new(2, vec![a(0, 1, 1.0)]);
        assert!(!mmc.run());
        assert_eq!(mmc.termination_cause(), TerminationCause::NoCycle);
    }
}
