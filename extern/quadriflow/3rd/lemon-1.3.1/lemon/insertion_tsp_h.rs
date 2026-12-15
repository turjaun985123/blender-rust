//! Insertion TSP heuristics with nearest/farthest/cheapest/random node selection.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `insertion_tsp.h`. Self-contained on plain index/edge-list
//! inputs instead of LEMON graph/map template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/insertion_tsp.h";
pub const ORIGINAL_LINES: u32 = 533;
pub const STATUS: &str = "written-partial: template selection/insertion functor traits; the four selection rules and cheapest insertion are implemented";


pub type CostMatrix = Vec<Vec<f64>>;

/// LEMON `InsertionTsp::SelectionRule`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectionRule { Nearest, Farthest, Cheapest, Random }

/// Grow a tour from a 2-node seed: repeatedly select an outside
/// node by `rule`, then insert it at its cheapest position
/// (LEMON's default insertion). `seed` drives the random rule
/// deterministically (xorshift64), so runs are reproducible.
#[derive(Clone, Debug)]
pub struct InsertionTsp {
    rule: SelectionRule,
    seed: u64,
    tour: Vec<usize>,
    tour_cost: f64,
}
impl Default for InsertionTsp {
    fn default() -> Self { Self::new(SelectionRule::Cheapest) }
}
impl InsertionTsp {
    pub fn new(rule: SelectionRule) -> Self {
        Self { rule, seed: 0x9E37_79B9_7F4A_7C15, tour: Vec::new(), tour_cost: 0.0 }
    }
    pub fn with_seed(mut self, seed: u64) -> Self { self.seed = seed.max(1); self }
    pub fn selection_rule(&self) -> SelectionRule { self.rule }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.seed;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.seed = x; x
    }
    /// Cheapest insertion delta of `v` into `tour`, and its position.
    fn best_insertion(cost: &CostMatrix, tour: &[usize], v: usize) -> (f64, usize) {
        let mut best = (f64::INFINITY, 0usize);
        for i in 0..tour.len() {
            let a = tour[i];
            let b = tour[(i + 1) % tour.len()];
            let delta = cost[a][v] + cost[v][b] - cost[a][b];
            if delta < best.0 { best = (delta, i + 1); }
        }
        best
    }
    fn select(&mut self, cost: &CostMatrix, outside: &[usize]) -> usize {
        match self.rule {
            SelectionRule::Random => outside[(self.next_rand() as usize) % outside.len()],
            SelectionRule::Nearest | SelectionRule::Farthest => {
                // Distance to the tour = min edge to a tour node.
                let key = |&v: &usize| self.tour.iter().map(|&t| cost[v][t])
                    .fold(f64::INFINITY, f64::min);
                if self.rule == SelectionRule::Nearest {
                    *outside.iter().min_by(|a, b| key(a).total_cmp(&key(b))).unwrap()
                } else {
                    *outside.iter().max_by(|a, b| key(a).total_cmp(&key(b))).unwrap()
                }
            }
            SelectionRule::Cheapest => *outside.iter()
                .min_by(|&&a, &&b| Self::best_insertion(cost, &self.tour, a).0
                    .total_cmp(&Self::best_insertion(cost, &self.tour, b).0))
                .unwrap(),
        }
    }
    /// Run on an n x n cost matrix; returns tour cost or `None`
    /// for n < 2, ragged, or non-finite off-diagonal entries.
    pub fn run(&mut self, cost: &CostMatrix) -> Option<f64> {
        let n = cost.len();
        self.tour.clear(); self.tour_cost = 0.0;
        if n < 2 || cost.iter().any(|r| r.len() != n) { return None; }
        for u in 0..n { for v in 0..n {
            if u != v && !cost[u][v].is_finite() { return None; }
        } }
        // Seed tour: node 0 plus its nearest neighbour.
        let second = (1..n).min_by(|&a, &b| cost[0][a].total_cmp(&cost[0][b]))?;
        self.tour = vec![0, second];
        let mut outside: Vec<usize> = (0..n).filter(|&v| v != 0 && v != second).collect();
        while !outside.is_empty() {
            let v = self.select(cost, &outside);
            outside.retain(|&x| x != v);
            let (_, pos) = Self::best_insertion(cost, &self.tour, v);
            self.tour.insert(pos, v);
        }
        self.tour_cost = tour_cost(cost, &self.tour);
        Some(self.tour_cost)
    }
    pub fn tour_nodes(&self) -> &[usize] { &self.tour }
    pub fn tour_cost(&self) -> f64 { self.tour_cost }
}

/// Closed-tour cost of `tour` under `cost`.
pub fn tour_cost(cost: &CostMatrix, tour: &[usize]) -> f64 {
    if tour.len() < 2 { return 0.0; }
    (0..tour.len()).map(|i| cost[tour[i]][tour[(i + 1) % tour.len()]]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn square() -> CostMatrix {
        vec![vec![0.0, 1.0, 2.0, 1.0], vec![1.0, 0.0, 1.0, 2.0],
             vec![2.0, 1.0, 0.0, 1.0], vec![1.0, 2.0, 1.0, 0.0]]
    }
    #[test]
    fn all_rules_find_square_perimeter() {
        for rule in [SelectionRule::Nearest, SelectionRule::Farthest,
                     SelectionRule::Cheapest, SelectionRule::Random] {
            let mut tsp = InsertionTsp::new(rule).with_seed(42);
            assert_eq!(tsp.run(&square()), Some(4.0), "{rule:?}");
            let mut seen = tsp.tour_nodes().to_vec();
            seen.sort_unstable();
            assert_eq!(seen, vec![0, 1, 2, 3]);
        }
    }
    #[test]
    fn rejects_bad_input() {
        let mut tsp = InsertionTsp::default();
        assert_eq!(tsp.run(&vec![vec![0.0]]), None);
        assert_eq!(tsp.run(&vec![vec![0.0, f64::NAN], vec![1.0, 0.0]]), None);
    }
}
