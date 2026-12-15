//! Greedy TSP heuristic: add cheapest edges that keep degree <= 2 and create no subtour.
//!
//! Port of LEMON (EGRES, Boost Software License 1.0; see upstream
//! LICENSE) header `greedy_tsp.h`. Self-contained on plain index/edge-list
//! inputs instead of LEMON graph/map template concepts.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/greedy_tsp.h";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written";


/// Complete-graph costs: `cost[u][v]`, symmetric, diagonal ignored.
pub type CostMatrix = Vec<Vec<f64>>;

/// LEMON `GreedyTsp`: sort all edges by cost, accept an edge when
/// both endpoints still have degree < 2 and it does not close a
/// cycle before the tour is complete; finally read the tour off
/// the accepted 2-regular spanning subgraph.
#[derive(Clone, Debug, Default)]
pub struct GreedyTsp {
    tour: Vec<usize>,
    tour_cost: f64,
}
impl GreedyTsp {
    pub fn new() -> Self { Self::default() }
    /// Run on `cost` (n x n). Returns the tour cost, or `None`
    /// when n < 2 or the matrix is ragged / non-finite off-diagonal.
    pub fn run(&mut self, cost: &CostMatrix) -> Option<f64> {
        let n = cost.len();
        self.tour.clear();
        self.tour_cost = 0.0;
        if n < 2 || cost.iter().any(|row| row.len() != n) { return None; }
        if n == 2 {
            self.tour = vec![0, 1];
            self.tour_cost = 2.0 * cost[0][1];
            return Some(self.tour_cost);
        }
        let mut edges: Vec<(usize, usize)> = Vec::with_capacity(n * (n - 1) / 2);
        for u in 0..n { for v in u + 1..n {
            if !cost[u][v].is_finite() { return None; }
            edges.push((u, v));
        } }
        edges.sort_by(|&(a, b), &(c, d)| cost[a][b].total_cmp(&cost[c][d]));
        // Union-find over paths, plus endpoint degree bookkeeping.
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x { let p = parent[x]; parent[x] = parent[p]; x = p; }
            x
        }
        let mut degree = vec![0usize; n];
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut accepted = 0usize;
        for (u, v) in edges {
            if degree[u] >= 2 || degree[v] >= 2 { continue; }
            let (ru, rv) = (find(&mut parent, u), find(&mut parent, v));
            // Closing a cycle is allowed only as the final edge.
            if ru == rv && accepted + 1 < n { continue; }
            parent[ru] = rv;
            degree[u] += 1; degree[v] += 1;
            adj[u].push(v); adj[v].push(u);
            accepted += 1;
            if accepted == n { break; }
        }
        if accepted != n { return None; }
        // Walk the single cycle.
        let mut tour = Vec::with_capacity(n);
        let (mut prev, mut cur) = (usize::MAX, 0usize);
        for _ in 0..n {
            tour.push(cur);
            let next = adj[cur].iter().copied().find(|&w| w != prev)?;
            prev = cur; cur = next;
        }
        self.tour_cost = tour_cost(cost, &tour);
        self.tour = tour;
        Some(self.tour_cost)
    }
    /// Tour nodes in visit order (start not repeated at the end).
    pub fn tour_nodes(&self) -> &[usize] { &self.tour }
    pub fn tour_cost(&self) -> f64 { self.tour_cost }
}

/// Closed-tour cost of `tour` under `cost`.
pub fn tour_cost(cost: &CostMatrix, tour: &[usize]) -> f64 {
    if tour.len() < 2 { return 0.0; }
    tour.iter().zip(tour.iter().cycle().skip(1)).take(tour.len())
        .map(|(&a, &b)| cost[a][b]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn square_tour_is_perimeter() {
        // Unit square: sides 1, diagonals 2.
        let cost = vec![
            vec![0.0, 1.0, 2.0, 1.0], vec![1.0, 0.0, 1.0, 2.0],
            vec![2.0, 1.0, 0.0, 1.0], vec![1.0, 2.0, 1.0, 0.0]];
        let mut tsp = GreedyTsp::new();
        assert_eq!(tsp.run(&cost), Some(4.0));
        assert_eq!(tsp.tour_nodes().len(), 4);
    }
    #[test]
    fn rejects_ragged_and_tiny() {
        let mut tsp = GreedyTsp::new();
        assert_eq!(tsp.run(&vec![vec![0.0]]), None);
        assert_eq!(tsp.run(&vec![vec![0.0, 1.0], vec![1.0]]), None);
        assert_eq!(tsp.run(&vec![vec![0.0, 3.0], vec![3.0, 0.0]]), Some(6.0));
    }
}
