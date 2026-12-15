//! Grosso-Locatelli-Pullan iterated local search for maximum clique.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `grosso_locatelli_pullan_mc.h`. Self-contained on plain index/edge-list
//! inputs instead of LEMON graph/map template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/grosso_locatelli_pullan_mc.h";
pub const ORIGINAL_LINES: u32 = 840;
pub const STATUS: &str = "written-partial: exact penalty/degree selection-rule internals approximated by scored greedy choice; LEMON graph/map concepts and CliqueNodeIt iterator type";


/// LEMON `SelectionRule`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectionRule { Random, DegreeBased, PenaltyBased }
/// LEMON `TerminationCause`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TerminationCause { IterationLimit, StepLimit, SizeLimit }

/// Maximum-clique heuristic (LEMON `GrossoLocatelliPullanMc`):
/// repeated greedy expansion to a maximal clique, 1-swap local
/// improvement (exchange one clique node for two outside nodes
/// when possible), and perturbation restarts keeping the best.
/// Deterministic for a fixed seed.
#[derive(Clone, Debug)]
pub struct GrossoLocatelliPullanMc {
    n: usize,
    adj: Vec<Vec<bool>>,
    rule: SelectionRule,
    iteration_limit: usize,
    step_limit: usize,
    size_limit: usize,
    seed: u64,
    best: Vec<usize>,
    cause: Option<TerminationCause>,
}
impl GrossoLocatelliPullanMc {
    /// `edges` are undirected pairs over `node_num` nodes.
    pub fn new(node_num: usize, edges: &[(usize, usize)]) -> Self {
        let mut adj = vec![vec![false; node_num]; node_num];
        for &(u, v) in edges {
            if u < node_num && v < node_num && u != v {
                adj[u][v] = true; adj[v][u] = true;
            }
        }
        Self { n: node_num, adj, rule: SelectionRule::PenaltyBased,
               iteration_limit: 1000, step_limit: usize::MAX,
               size_limit: usize::MAX, seed: 0x2545_F491_4F6C_DD1D,
               best: Vec::new(), cause: None }
    }
    pub fn set_selection_rule(&mut self, rule: SelectionRule) { self.rule = rule; }
    pub fn set_iteration_limit(&mut self, limit: usize) { self.iteration_limit = limit; }
    pub fn set_step_limit(&mut self, limit: usize) { self.step_limit = limit; }
    pub fn set_size_limit(&mut self, limit: usize) { self.size_limit = limit; }
    pub fn set_seed(&mut self, seed: u64) { self.seed = seed.max(1); }
    fn rand(&mut self) -> u64 {
        let mut x = self.seed;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.seed = x; x
    }
    fn degree(&self, v: usize) -> usize { self.adj[v].iter().filter(|&&x| x).count() }
    /// Candidates adjacent to every clique member.
    fn candidates(&self, clique: &[usize], banned: &[bool]) -> Vec<usize> {
        (0..self.n).filter(|&v| !banned[v] && !clique.contains(&v)
            && clique.iter().all(|&c| self.adj[v][c])).collect()
    }
    fn pick(&mut self, cands: &[usize], penalty: &[usize]) -> usize {
        match self.rule {
            SelectionRule::Random => cands[(self.rand() as usize) % cands.len()],
            SelectionRule::DegreeBased => *cands.iter()
                .max_by_key(|&&v| self.degree(v)).unwrap(),
            SelectionRule::PenaltyBased => *cands.iter()
                .min_by_key(|&&v| penalty[v]).unwrap(),
        }
    }
    /// One expansion + swap-improvement round from `start`.
    fn local_search(&mut self, start: Vec<usize>, penalty: &mut [usize],
                    steps: &mut usize) -> Vec<usize> {
        let mut clique = start;
        loop {
            // Greedy expansion to maximality.
            loop {
                let cands = self.candidates(&clique, &vec![false; self.n]);
                if cands.is_empty() { break; }
                let v = self.pick(&cands, penalty);
                clique.push(v);
                *steps += 1;
            }
            // 1-for-2 swap: drop one member, gain two.
            let mut improved = false;
            'outer: for i in 0..clique.len() {
                let mut rest = clique.clone();
                let dropped = rest.remove(i);
                let mut banned = vec![false; self.n];
                banned[dropped] = true;
                let cands = self.candidates(&rest, &banned);
                for a in 0..cands.len() {
                    for b in a + 1..cands.len() {
                        if self.adj[cands[a]][cands[b]] {
                            rest.push(cands[a]); rest.push(cands[b]);
                            clique = rest;
                            improved = true;
                            *steps += 1;
                            break 'outer;
                        }
                    }
                }
            }
            if !improved { return clique; }
            if *steps >= self.step_limit { return clique; }
        }
    }
    pub fn run(&mut self) {
        self.best.clear();
        self.cause = Some(TerminationCause::IterationLimit);
        if self.n == 0 { return; }
        let mut penalty = vec![0usize; self.n];
        let mut steps = 0usize;
        for _ in 0..self.iteration_limit {
            // Perturbed restart: random start node, sometimes a
            // random subset of the incumbent.
            let start = if !self.best.is_empty() && self.rand() % 2 == 0 {
                let mut s: Vec<usize> = self.best.iter().copied()
                    .filter(|_| self.rand() % 3 != 0).collect();
                if s.is_empty() { s.push((self.rand() as usize) % self.n); }
                s
            } else {
                vec![(self.rand() as usize) % self.n]
            };
            let clique = self.local_search(start, &mut penalty, &mut steps);
            for &v in &clique { penalty[v] += 1; }
            if clique.len() > self.best.len() {
                self.best = clique;
                if self.best.len() >= self.size_limit {
                    self.cause = Some(TerminationCause::SizeLimit);
                    return;
                }
            }
            if steps >= self.step_limit {
                self.cause = Some(TerminationCause::StepLimit);
                return;
            }
        }
    }
    pub fn clique_size(&self) -> usize { self.best.len() }
    pub fn clique_nodes(&self) -> &[usize] { &self.best }
    /// Boolean membership map (LEMON `cliqueMap`).
    pub fn clique_map(&self) -> Vec<bool> {
        let mut map = vec![false; self.n];
        for &v in &self.best { map[v] = true; }
        map
    }
    pub fn termination_cause(&self) -> Option<TerminationCause> { self.cause }
    /// Verify the stored set really is a clique.
    pub fn is_clique(&self) -> bool {
        self.best.iter().all(|&u| self.best.iter()
            .all(|&v| u == v || self.adj[u][v]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_planted_clique() {
        // K5 on 0..5 plus a pendant path.
        let mut edges = Vec::new();
        for u in 0..5 { for v in u + 1..5 { edges.push((u, v)); } }
        edges.extend([(4, 5), (5, 6), (6, 7)]);
        for rule in [SelectionRule::Random, SelectionRule::DegreeBased,
                     SelectionRule::PenaltyBased] {
            let mut mc = GrossoLocatelliPullanMc::new(8, &edges);
            mc.set_selection_rule(rule);
            mc.set_iteration_limit(200);
            mc.run();
            assert_eq!(mc.clique_size(), 5, "{rule:?}");
            assert!(mc.is_clique());
        }
    }
    #[test]
    fn empty_and_edgeless() {
        let mut mc = GrossoLocatelliPullanMc::new(4, &[]);
        mc.run();
        assert_eq!(mc.clique_size(), 1);
    }
}
