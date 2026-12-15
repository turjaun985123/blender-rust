//! NearestNeighborTsp: nearest neighbor heuristic for the symmetric TSP.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/nearest_neighbor_tsp.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: the upstream FullGraph + CostMap template
//! parameters become a node count plus a cost closure over node ids,
//! as in the sibling opt2_tsp port. Costs are assumed symmetric.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/nearest_neighbor_tsp.h";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written";

use std::collections::VecDeque;

/// Nearest neighbor heuristic. It starts with a minimum cost edge and
/// at each step connects the nearest unvisited node to either end of
/// the current path (whichever end offers the cheaper edge), finally
/// closing the path into a tour. Runs in O(n^2) time; it quickly finds
/// a relatively short tour for most instances but can yield a really
/// bad one in special cases.
pub struct NearestNeighborTsp {
    n: usize,
    cost: Box<dyn Fn(usize, usize) -> i64>,
    path: Vec<usize>,
    sum: i64,
}

impl NearestNeighborTsp {
    pub fn new<F: Fn(usize, usize) -> i64 + 'static>(node_count: usize, cost: F) -> Self {
        NearestNeighborTsp {
            n: node_count,
            cost: Box::new(cost),
            path: Vec::new(),
            sum: 0,
        }
    }

    /// Build from a full cost matrix (row-major, `n * n` entries).
    pub fn from_matrix(n: usize, matrix: Vec<i64>) -> Self {
        assert_eq!(matrix.len(), n * n);
        Self::new(n, move |a, b| matrix[a * n + b])
    }

    fn edge(&self, a: usize, b: usize) -> i64 {
        (self.cost)(a, b)
    }

    /// Runs the algorithm and returns the total cost of the found tour.
    pub fn run(&mut self) -> i64 {
        self.path.clear();
        if self.n == 0 {
            self.sum = 0;
            return self.sum;
        }
        if self.n == 1 {
            self.path.push(0);
            self.sum = 0;
            return self.sum;
        }

        // Minimum cost edge of the full graph (upstream mapMin).
        let (mut n1, mut n2) = (0usize, 1usize);
        let mut best = i64::MAX;
        for a in 0..self.n {
            for b in (a + 1)..self.n {
                let c = self.edge(a, b);
                if c < best {
                    best = c;
                    n1 = a;
                    n2 = b;
                }
            }
        }

        let mut path_dq: VecDeque<usize> = VecDeque::new();
        path_dq.push_back(n1);
        path_dq.push_back(n2);
        let mut used = vec![false; self.n];
        used[n1] = true;
        used[n2] = true;

        // Cheapest target from each path end to an unvisited node,
        // cached across steps exactly as upstream caches
        // min_edge1/min_edge2: an end's cached edge is only recomputed
        // after that end grows or its target is taken by the other end.
        let mut min_edge1: Option<usize> = None;
        let mut min_edge2: Option<usize> = None;
        while path_dq.len() != self.n {
            if min_edge1.is_none() {
                min_edge1 = self.nearest_unused(n1, &used);
            }
            if min_edge2.is_none() {
                min_edge2 = self.nearest_unused(n2, &used);
            }
            let t1 = min_edge1.expect("unvisited node exists");
            let t2 = min_edge2.expect("unvisited node exists");
            if self.edge(n1, t1) < self.edge(n2, t2) {
                n1 = t1;
                path_dq.push_front(n1);
                used[n1] = true;
                min_edge1 = None;
                if t2 == n1 {
                    min_edge2 = None;
                }
            } else {
                n2 = t2;
                path_dq.push_back(n2);
                used[n2] = true;
                min_edge2 = None;
                if t1 == n2 {
                    min_edge1 = None;
                }
            }
        }

        self.path = path_dq.into_iter().collect();
        self.sum = self
            .path
            .iter()
            .zip(self.path.iter().cycle().skip(1))
            .take(self.path.len())
            .map(|(&a, &b)| self.edge(a, b))
            .sum();
        self.sum
    }

    fn nearest_unused(&self, from: usize, used: &[bool]) -> Option<usize> {
        let mut best: Option<usize> = None;
        for to in 0..self.n {
            if to == from || used[to] {
                continue;
            }
            if best.map_or(true, |b| self.edge(from, to) < self.edge(from, b)) {
                best = Some(to);
            }
        }
        best
    }

    /// The total cost of the found tour. `run` must be called first.
    pub fn tour_cost(&self) -> i64 {
        self.sum
    }

    /// The node sequence of the found tour. `run` must be called first.
    pub fn tour_nodes(&self) -> &[usize] {
        &self.path
    }

    /// Copies the tour node sequence into an output sink (upstream's
    /// iterator overload of `tourNodes`).
    pub fn tour_nodes_into(&self, out: &mut Vec<usize>) {
        out.extend_from_slice(&self.path);
    }

    /// The found tour as a list of arcs `(from, to)`, including the
    /// closing arc back to the first node (upstream `tour(Path&)`).
    pub fn tour_arcs(&self) -> Vec<(usize, usize)> {
        let mut arcs = Vec::new();
        for w in self.path.windows(2) {
            arcs.push((w[0], w[1]));
        }
        if self.path.len() >= 2 {
            arcs.push((*self.path.last().unwrap(), self.path[0]));
        }
        arcs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_cost(positions: &[i64]) -> NearestNeighborTsp {
        let p = positions.to_vec();
        NearestNeighborTsp::new(p.len(), move |a, b| (p[a] - p[b]).abs())
    }

    #[test]
    fn degenerate_sizes() {
        let mut t = line_cost(&[]);
        assert_eq!(t.run(), 0);
        assert!(t.tour_nodes().is_empty());
        let mut t = line_cost(&[7]);
        assert_eq!(t.run(), 0);
        assert_eq!(t.tour_nodes(), &[0]);
        assert!(t.tour_arcs().is_empty());
    }

    #[test]
    fn points_on_a_line() {
        // Positions 0,2,3,10: min edge 1-2 (cost 1), grows to 0 then
        // to 3; tour 0-1-2-3-0 costs 2+1+7+10 = 20 (optimal).
        let mut t = line_cost(&[0, 2, 3, 10]);
        assert_eq!(t.run(), 20);
        assert_eq!(t.tour_cost(), 20);
        let mut nodes = t.tour_nodes().to_vec();
        nodes.sort_unstable();
        assert_eq!(nodes, vec![0, 1, 2, 3]);
        assert_eq!(t.tour_arcs().len(), 4);
    }

    #[test]
    fn square() {
        // Unit square corners; any nearest-neighbor tour costs 4.
        let pts = [(0i64, 0i64), (1, 0), (1, 1), (0, 1)];
        let mut t = NearestNeighborTsp::new(4, move |a, b| {
            (pts[a].0 - pts[b].0).abs() + (pts[a].1 - pts[b].1).abs()
        });
        assert_eq!(t.run(), 4);
    }
}
