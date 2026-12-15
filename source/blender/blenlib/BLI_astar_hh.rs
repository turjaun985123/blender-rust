//! Rust port of upstream Blender file `source/blender/blenlib/BLI_astar.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_astar.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 152;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! A* shortest-path graph types. The upstream `void *custom_data` fields
//! become generic parameters (`N` per node, `L` per link, `S` per solution);
//! the arena/listbase storage becomes plain `Vec`s. The solver itself lives
//! in the `intern/astar.cc` port; the same algorithm is provided here as
//! [`AStarGraph::solve`] so this header port is usable on its own.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// A link between two nodes (`BLI_AStarGNLink`).
#[derive(Clone, Debug)]
pub struct AStarLink<L> {
    pub nodes: [usize; 2],
    /// Length/cost of the link.
    pub cost: f32,
    pub custom_data: L,
}

impl<L> AStarLink<L> {
    /// Index of the node at the other end of this link from `idx`
    /// (`BLI_astar_node_link_other_node`).
    pub fn other_node(&self, idx: usize) -> usize {
        if self.nodes[0] == idx { self.nodes[1] } else { self.nodes[0] }
    }
}

/// A graph node (`BLI_AStarGNode`): indices of incident links plus user data.
#[derive(Clone, Debug)]
pub struct AStarNode<N> {
    pub neighbor_links: Vec<usize>,
    pub custom_data: Option<N>,
}

/// Result/runtime state of one solve (`BLI_AStarSolution`).
#[derive(Clone, Debug)]
pub struct AStarSolution<S> {
    /// Walked links in the found path, as set by upstream (`g_steps + 1` at
    /// the destination; 0 when source == destination or no path was found).
    pub steps: usize,
    /// Previous node on the path, per node (`usize::MAX` for the source).
    pub prev_nodes: Vec<usize>,
    /// Link used to reach each node, per node.
    pub prev_links: Vec<Option<usize>>,
    pub custom_data: Option<S>,
    pub done_nodes: Vec<bool>,
    pub g_costs: Vec<f32>,
    pub g_steps: Vec<usize>,
}

impl<S> Default for AStarSolution<S> {
    fn default() -> Self {
        Self {
            steps: 0,
            prev_nodes: Vec::new(),
            prev_links: Vec::new(),
            custom_data: None,
            done_nodes: Vec::new(),
            g_costs: Vec::new(),
            g_steps: Vec::new(),
        }
    }
}

impl<S> AStarSolution<S> {
    /// Reconstruct the path source..=destination, if one was found.
    pub fn path_to(&self, dst: usize) -> Option<Vec<usize>> {
        if dst >= self.prev_nodes.len() {
            return None;
        }
        let mut path = vec![dst];
        let mut cur = dst;
        while self.prev_nodes[cur] != usize::MAX {
            cur = self.prev_nodes[cur];
            path.push(cur);
            if path.len() > self.prev_nodes.len() {
                return None;
            }
        }
        path.reverse();
        Some(path)
    }
    /// `BLI_astar_solution_clear`: drop solve data, keep the allocation.
    pub fn clear(&mut self) {
        self.steps = 0;
        self.prev_nodes.clear();
        self.prev_links.clear();
        self.custom_data = None;
        self.done_nodes.clear();
        self.g_costs.clear();
        self.g_steps.clear();
    }
}

/// The graph (`BLI_AStarGraph`).
#[derive(Clone, Debug)]
pub struct AStarGraph<N, L> {
    pub nodes: Vec<AStarNode<N>>,
    pub links: Vec<AStarLink<L>>,
}

impl<N, L> AStarGraph<N, L> {
    /// `BLI_astar_graph_init`: graph with `node_num` empty nodes.
    pub fn new(node_num: usize) -> Self {
        Self {
            nodes: (0..node_num)
                .map(|_| AStarNode { neighbor_links: Vec::new(), custom_data: None })
                .collect(),
            links: Vec::new(),
        }
    }
    pub fn node_num(&self) -> usize {
        self.nodes.len()
    }
    /// `BLI_astar_node_init`.
    pub fn node_init(&mut self, node_index: usize, custom_data: N) {
        self.nodes[node_index].custom_data = Some(custom_data);
    }
    /// `BLI_astar_node_link_add`: undirected link, visible from both nodes.
    pub fn node_link_add(&mut self, n1: usize, n2: usize, cost: f32, custom_data: L) {
        let idx = self.links.len();
        self.links.push(AStarLink { nodes: [n1, n2], cost, custom_data });
        self.nodes[n1].neighbor_links.push(idx);
        self.nodes[n2].neighbor_links.push(idx);
    }
    /// `BLI_astar_solution_init`.
    pub fn solution_init<S>(&self, custom_data: Option<S>) -> AStarSolution<S> {
        let n = self.nodes.len();
        AStarSolution {
            steps: 0,
            prev_nodes: vec![usize::MAX; n],
            prev_links: vec![None; n],
            custom_data,
            done_nodes: vec![false; n],
            g_costs: vec![f32::MAX; n],
            g_steps: vec![0; n],
        }
    }
    /// `BLI_astar_graph_solve`. `f_cost` estimates the total cost through
    /// `next` (it receives the link used, or `None` for the source, plus
    /// current/next/destination indices) and must not overestimate.
    /// `max_steps == 0` means unlimited. Returns true when a path exists.
    pub fn solve<S, F>(
        &self,
        src: usize,
        dst: usize,
        mut f_cost: F,
        solution: &mut AStarSolution<S>,
        max_steps: usize,
    ) -> bool
    where
        F: FnMut(&Self, &AStarSolution<S>, Option<usize>, Option<usize>, usize, usize) -> f32,
    {
        #[derive(PartialEq)]
        struct Entry {
            f: f32,
            node: usize,
        }
        impl Eq for Entry {}
        impl PartialOrd for Entry {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Entry {
            fn cmp(&self, other: &Self) -> Ordering {
                // BinaryHeap is a max-heap; invert for min-first pops.
                other.f.total_cmp(&self.f)
            }
        }
        solution.steps = 0;
        solution.prev_nodes[src] = usize::MAX;
        solution.done_nodes.iter_mut().for_each(|d| *d = false);
        solution.g_costs.iter_mut().for_each(|c| *c = f32::MAX);
        solution.g_costs[src] = 0.0;
        solution.g_steps[src] = 0;
        if src == dst {
            return true;
        }
        let mut todo = BinaryHeap::new();
        let f = f_cost(self, solution, None, None, src, dst);
        todo.push(Entry { f, node: src });
        while let Some(Entry { node: curr, .. }) = todo.pop() {
            if solution.done_nodes[curr] {
                continue;
            }
            if max_steps != 0 && solution.g_steps[curr] > max_steps {
                continue;
            }
            if curr == dst {
                solution.steps = solution.g_steps[curr] + 1;
                return true;
            }
            solution.done_nodes[curr] = true;
            for &link_idx in &self.nodes[curr].neighbor_links {
                let link = &self.links[link_idx];
                let next = link.other_node(curr);
                if solution.done_nodes[next] {
                    continue;
                }
                let g = solution.g_costs[curr] + link.cost;
                if g < solution.g_costs[next] {
                    solution.prev_nodes[next] = curr;
                    solution.prev_links[next] = Some(link_idx);
                    solution.g_costs[next] = g;
                    solution.g_steps[next] = solution.g_steps[curr] + 1;
                    let f = f_cost(self, solution, Some(link_idx), Some(curr), next, dst);
                    todo.push(Entry { f, node: next });
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_cheapest_path() {
        let mut g: AStarGraph<(), ()> = AStarGraph::new(4);
        g.node_link_add(0, 1, 1.0, ());
        g.node_link_add(1, 3, 1.0, ());
        g.node_link_add(0, 2, 5.0, ());
        g.node_link_add(2, 3, 1.0, ());
        let mut sol = g.solution_init::<()>(None);
        // Dijkstra: f = g cost so far.
        let ok = g.solve(0, 3, |_, s, _, _, next, _| s.g_costs[next], &mut sol, 0);
        assert!(ok);
        assert_eq!(sol.path_to(3), Some(vec![0, 1, 3]));
        assert_eq!(sol.g_costs[3], 2.0);
    }
    #[test]
    fn unreachable_and_same_node() {
        let g: AStarGraph<(), ()> = AStarGraph::new(2);
        let mut sol = g.solution_init::<()>(None);
        assert!(!g.solve(0, 1, |_, _, _, _, _, _| 0.0, &mut sol, 0));
        assert!(g.solve(1, 1, |_, _, _, _, _, _| 0.0, &mut sol, 0));
        assert_eq!(sol.steps, 0);
    }
}
