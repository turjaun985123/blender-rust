//! Rust port of upstream Blender file `source/blender/blenlib/intern/astar.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/astar.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 230;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! A* solver implementation. Upstream keeps graph/solution data in two
//! memory arenas and neighbor links in intrusive lists; here owned `Vec`s
//! hold the same data and `void *custom_data` becomes generic parameters.
//! The search itself follows upstream exactly, including duplicate heap
//! entries for improved nodes, the `max_steps` skip, and
//! `steps = g_steps[dst] + 1` on success (0 when source == destination).

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Clone, Debug)]
pub struct AStarLink<L> {
    pub nodes: [usize; 2],
    pub cost: f32,
    pub custom_data: L,
}

#[derive(Clone, Debug)]
pub struct AStarNode<N> {
    /// Indices into `AStarGraph::links`.
    pub neighbor_links: Vec<usize>,
    pub custom_data: Option<N>,
}

#[derive(Clone, Debug, Default)]
pub struct AStarGraph<N, L> {
    pub nodes: Vec<AStarNode<N>>,
    pub links: Vec<AStarLink<L>>,
    pub custom_data: Option<N>,
}

#[derive(Clone, Debug, Default)]
pub struct AStarSolution<S> {
    pub steps: usize,
    pub prev_nodes: Vec<usize>,
    pub prev_links: Vec<Option<usize>>,
    pub custom_data: Option<S>,
    pub done_nodes: Vec<bool>,
    pub g_costs: Vec<f32>,
    pub g_steps: Vec<usize>,
}

/// `BLI_astar_graph_init`.
pub fn bli_astar_graph_init<N, L>(graph: &mut AStarGraph<N, L>, node_num: usize, custom: Option<N>) {
    graph.nodes = (0..node_num)
        .map(|_| AStarNode { neighbor_links: Vec::new(), custom_data: None })
        .collect();
    graph.links.clear();
    graph.custom_data = custom;
}

/// `BLI_astar_graph_free` (dropping is the free; this resets in place).
pub fn bli_astar_graph_free<N, L>(graph: &mut AStarGraph<N, L>) {
    graph.nodes.clear();
    graph.links.clear();
    graph.custom_data = None;
}

/// `BLI_astar_node_init`.
pub fn bli_astar_node_init<N, L>(graph: &mut AStarGraph<N, L>, node_index: usize, custom: N) {
    graph.nodes[node_index].custom_data = Some(custom);
}

/// `BLI_astar_node_link_add`: the link is registered on both endpoints.
pub fn bli_astar_node_link_add<N, L>(
    graph: &mut AStarGraph<N, L>,
    node1: usize,
    node2: usize,
    cost: f32,
    custom: L,
) {
    let idx = graph.links.len();
    graph.links.push(AStarLink { nodes: [node1, node2], cost, custom_data: custom });
    graph.nodes[node1].neighbor_links.push(idx);
    graph.nodes[node2].neighbor_links.push(idx);
}

/// `BLI_astar_node_link_other_node`.
pub fn bli_astar_node_link_other_node<L>(link: &AStarLink<L>, idx: usize) -> usize {
    if link.nodes[0] == idx { link.nodes[1] } else { link.nodes[0] }
}

/// `BLI_astar_solution_init`.
pub fn bli_astar_solution_init<N, L, S>(
    graph: &AStarGraph<N, L>,
    solution: &mut AStarSolution<S>,
    custom: Option<S>,
) {
    let n = graph.nodes.len();
    solution.steps = 0;
    solution.prev_nodes = vec![usize::MAX; n];
    solution.prev_links = vec![None; n];
    solution.custom_data = custom;
    solution.done_nodes = vec![false; n];
    solution.g_costs = vec![f32::MAX; n];
    solution.g_steps = vec![0; n];
}

/// `BLI_astar_solution_clear`: must be called between solves upstream;
/// here it drops the per-solve arrays but keeps the struct reusable.
pub fn bli_astar_solution_clear<S>(solution: &mut AStarSolution<S>) {
    solution.steps = 0;
    solution.prev_nodes.clear();
    solution.prev_links.clear();
    solution.custom_data = None;
    solution.done_nodes.clear();
    solution.g_costs.clear();
    solution.g_steps.clear();
}

/// `BLI_astar_solution_free`.
pub fn bli_astar_solution_free<S>(solution: &mut AStarSolution<S>) {
    bli_astar_solution_clear(solution);
    solution.prev_nodes.shrink_to_fit();
    solution.done_nodes.shrink_to_fit();
}

#[derive(PartialEq)]
struct Todo {
    f: f32,
    node: usize,
}
impl Eq for Todo {}
impl PartialOrd for Todo {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Todo {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.total_cmp(&self.f) // min-heap via BinaryHeap
    }
}

/// `BLI_astar_graph_solve`. `f_cost(graph, solution, link, curr, next, dst)`
/// estimates total path cost through `next`; `link`/`curr` are `None` for
/// the source. `max_steps == 0` is unlimited.
pub fn bli_astar_graph_solve<N, L, S, F>(
    graph: &AStarGraph<N, L>,
    src: usize,
    dst: usize,
    mut f_cost: F,
    solution: &mut AStarSolution<S>,
    max_steps: usize,
) -> bool
where
    F: FnMut(&AStarGraph<N, L>, &AStarSolution<S>, Option<usize>, Option<usize>, usize, usize) -> f32,
{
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
    let f = f_cost(graph, solution, None, None, src, dst);
    todo.push(Todo { f, node: src });
    while let Some(Todo { node: curr, .. }) = todo.pop() {
        if solution.done_nodes[curr] {
            continue; // stale duplicate heap entry
        }
        if max_steps != 0 && solution.g_steps[curr] > max_steps {
            continue;
        }
        if curr == dst {
            solution.steps = solution.g_steps[curr] + 1;
            return true;
        }
        solution.done_nodes[curr] = true;
        for &link_idx in &graph.nodes[curr].neighbor_links {
            let link = &graph.links[link_idx];
            let next = bli_astar_node_link_other_node(link, curr);
            if solution.done_nodes[next] {
                continue;
            }
            let g = solution.g_costs[curr] + link.cost;
            if g < solution.g_costs[next] {
                solution.prev_nodes[next] = curr;
                solution.prev_links[next] = Some(link_idx);
                solution.g_costs[next] = g;
                solution.g_steps[next] = solution.g_steps[curr] + 1;
                let f = f_cost(graph, solution, Some(link_idx), Some(curr), next, dst);
                todo.push(Todo { f, node: next });
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> AStarGraph<[f32; 2], ()> {
        // 3x3 grid, unit costs; node custom data = position.
        let mut g = AStarGraph::default();
        bli_astar_graph_init(&mut g, 9, None);
        for y in 0..3 {
            for x in 0..3 {
                bli_astar_node_init(&mut g, y * 3 + x, [x as f32, y as f32]);
                if x < 2 {
                    bli_astar_node_link_add(&mut g, y * 3 + x, y * 3 + x + 1, 1.0, ());
                }
                if y < 2 {
                    bli_astar_node_link_add(&mut g, y * 3 + x, (y + 1) * 3 + x, 1.0, ());
                }
            }
        }
        g
    }
    #[test]
    fn heuristic_solve_and_step_limit() {
        let g = grid();
        let mut sol = AStarSolution::default();
        bli_astar_solution_init(&g, &mut sol, None::<()>);
        let h = |g: &AStarGraph<[f32; 2], ()>, s: &AStarSolution<()>, _: Option<usize>, _: Option<usize>, next: usize, dst: usize| {
            let a = g.nodes[next].custom_data.unwrap();
            let b = g.nodes[dst].custom_data.unwrap();
            s.g_costs[next] + (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
        };
        assert!(bli_astar_graph_solve(&g, 0, 8, h, &mut sol, 0));
        assert_eq!(sol.g_costs[8], 4.0);
        assert_eq!(sol.g_steps[8], 4);
        // Path length 4 edges exceeds a 2-step limit.
        bli_astar_solution_init(&g, &mut sol, None::<()>);
        assert!(!bli_astar_graph_solve(&g, 0, 8, h, &mut sol, 2));
    }
}
