//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/connectivity.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! Connectivity algorithms over plain indices: undirected components,
//! strong components and cut arcs, biconnected (node/edge) components
//! and cut nodes/edges, topological order, DAG/tree checks, bipartite
//! colouring, and loop/parallel/simplicity checks. Undirected inputs
//! are edge lists, directed inputs arc lists, both `(usize, usize)`.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/connectivity.h";
pub const ORIGINAL_LINES: u32 = 1688;
pub const STATUS: &str =
    "written-partial: DFS/BFS visitor template machinery replaced by direct traversals over index lists";

use std::collections::VecDeque;

fn undirected_adj(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<(usize, usize)>> {
    let mut adj = vec![Vec::new(); n];
    for (i, &(u, v)) in edges.iter().enumerate() {
        if u < n && v < n {
            adj[u].push((v, i));
            if v != u {
                adj[v].push((u, i));
            }
        }
    }
    adj
}
fn directed_adj(n: usize, arcs: &[(usize, usize)], reverse: bool) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &(u, v) in arcs {
        if u < n && v < n {
            if reverse {
                adj[v].push(u);
            } else {
                adj[u].push(v);
            }
        }
    }
    adj
}

/// Component id per node (undirected), ids in discovery order.
pub fn connected_components(n: usize, edges: &[(usize, usize)]) -> Vec<i64> {
    let adj = undirected_adj(n, edges);
    let mut comp = vec![-1i64; n];
    let mut next = 0i64;
    for s in 0..n {
        if comp[s] >= 0 {
            continue;
        }
        let mut queue = VecDeque::from([s]);
        comp[s] = next;
        while let Some(u) = queue.pop_front() {
            for &(w, _) in &adj[u] {
                if comp[w] < 0 {
                    comp[w] = next;
                    queue.push_back(w);
                }
            }
        }
        next += 1;
    }
    comp
}
pub fn count_connected_components(n: usize, edges: &[(usize, usize)]) -> usize {
    connected_components(n, edges)
        .iter()
        .max()
        .map(|m| (m + 1) as usize)
        .unwrap_or(0)
}
pub fn connected(n: usize, edges: &[(usize, usize)]) -> bool {
    n <= 1 || count_connected_components(n, edges) == 1
}

/// Strongly connected component id per node (Kosaraju).
pub fn strongly_connected_components(n: usize, arcs: &[(usize, usize)]) -> Vec<i64> {
    let adj = directed_adj(n, arcs, false);
    let radj = directed_adj(n, arcs, true);
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for s in 0..n {
        if seen[s] {
            continue;
        }
        // Iterative DFS recording leave order.
        let mut stack = vec![(s, 0usize)];
        seen[s] = true;
        while let Some(&(u, i)) = stack.last() {
            if i < adj[u].len() {
                let w = adj[u][i];
                stack.last_mut().expect("stack").1 += 1;
                if !seen[w] {
                    seen[w] = true;
                    stack.push((w, 0));
                }
            } else {
                order.push(u);
                stack.pop();
            }
        }
    }
    let mut comp = vec![-1i64; n];
    let mut next = 0i64;
    for &s in order.iter().rev() {
        if comp[s] >= 0 {
            continue;
        }
        let mut stack = vec![s];
        comp[s] = next;
        while let Some(u) = stack.pop() {
            for &w in &radj[u] {
                if comp[w] < 0 {
                    comp[w] = next;
                    stack.push(w);
                }
            }
        }
        next += 1;
    }
    comp
}
pub fn count_strongly_connected_components(n: usize, arcs: &[(usize, usize)]) -> usize {
    strongly_connected_components(n, arcs)
        .iter()
        .max()
        .map(|m| (m + 1) as usize)
        .unwrap_or(0)
}
pub fn strongly_connected(n: usize, arcs: &[(usize, usize)]) -> bool {
    n <= 1 || count_strongly_connected_components(n, arcs) == 1
}
/// Arcs whose removal increases the number of strong components.
pub fn strongly_connected_cut_arcs(n: usize, arcs: &[(usize, usize)]) -> Vec<bool> {
    let base = count_strongly_connected_components(n, arcs);
    (0..arcs.len())
        .map(|i| {
            let rest: Vec<_> = arcs
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, &a)| a)
                .collect();
            count_strongly_connected_components(n, &rest) > base
        })
        .collect()
}

/// Bridges: edges whose removal disconnects their component.
pub fn bi_edge_connected_cut_edges(n: usize, edges: &[(usize, usize)]) -> Vec<bool> {
    let base = count_connected_components(n, edges);
    (0..edges.len())
        .map(|i| {
            if edges[i].0 == edges[i].1 {
                return false;
            }
            let rest: Vec<_> = edges
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, &e)| e)
                .collect();
            count_connected_components(n, &rest) > base
        })
        .collect()
}
/// 2-edge-connected components: components after removing bridges.
pub fn bi_edge_connected_components(n: usize, edges: &[(usize, usize)]) -> Vec<i64> {
    let bridges = bi_edge_connected_cut_edges(n, edges);
    let kept: Vec<_> = edges
        .iter()
        .zip(&bridges)
        .filter(|(_, &b)| !b)
        .map(|(&e, _)| e)
        .collect();
    connected_components(n, &kept)
}
pub fn count_bi_edge_connected_components(n: usize, edges: &[(usize, usize)]) -> usize {
    bi_edge_connected_components(n, edges)
        .iter()
        .max()
        .map(|m| (m + 1) as usize)
        .unwrap_or(0)
}
pub fn bi_edge_connected(n: usize, edges: &[(usize, usize)]) -> bool {
    connected(n, edges) && !bi_edge_connected_cut_edges(n, edges).contains(&true)
}

/// Cut nodes (articulation points): removal increases components of
/// the remaining graph.
pub fn bi_node_connected_cut_nodes(n: usize, edges: &[(usize, usize)]) -> Vec<bool> {
    (0..n)
        .map(|removed| {
            let rest: Vec<_> = edges
                .iter()
                .filter(|&&(u, v)| u != removed && v != removed)
                .copied()
                .collect();
            // Components among remaining nodes only.
            let comp = connected_components(n, &rest);
            let mut ids: Vec<i64> = (0..n)
                .filter(|&x| x != removed)
                .map(|x| comp[x])
                .collect();
            ids.sort_unstable();
            ids.dedup();
            let before_comp = connected_components(n, edges);
            let mut before: Vec<i64> = (0..n)
                .filter(|&x| x != removed)
                .map(|x| before_comp[x])
                .collect();
            before.sort_unstable();
            before.dedup();
            ids.len() > before.len()
        })
        .collect()
}

/// Biconnected components as component id per edge (DFS lowlink with an
/// edge stack). Isolated nodes form no edge component.
pub fn bi_node_connected_components(n: usize, edges: &[(usize, usize)]) -> Vec<i64> {
    let adj = undirected_adj(n, edges);
    let mut comp = vec![-1i64; edges.len()];
    let mut disc = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut time = 0usize;
    let mut next_comp = 0i64;
    let mut edge_stack: Vec<usize> = Vec::new();

    // Recursive formulation via an explicit closure is awkward; use a
    // small recursive helper struct-free fn through a trait object.
    fn dfs(
        u: usize,
        parent_edge: Option<usize>,
        adj: &[Vec<(usize, usize)>],
        disc: &mut [usize],
        low: &mut [usize],
        time: &mut usize,
        comp: &mut [i64],
        next_comp: &mut i64,
        stack: &mut Vec<usize>,
    ) {
        disc[u] = *time;
        low[u] = *time;
        *time += 1;
        for &(w, e) in &adj[u] {
            if Some(e) == parent_edge {
                continue;
            }
            if disc[w] == usize::MAX {
                stack.push(e);
                dfs(w, Some(e), adj, disc, low, time, comp, next_comp, stack);
                low[u] = low[u].min(low[w]);
                if low[w] >= disc[u] {
                    // Pop one biconnected component.
                    loop {
                        let popped = stack.pop().expect("edge stack");
                        comp[popped] = *next_comp;
                        if popped == e {
                            break;
                        }
                    }
                    *next_comp += 1;
                }
            } else if disc[w] < disc[u] {
                // Back edge to an ancestor: push once.
                stack.push(e);
                low[u] = low[u].min(disc[w]);
            }
        }
    }
    for s in 0..n {
        if disc[s] == usize::MAX {
            dfs(
                s,
                None,
                &adj,
                &mut disc,
                &mut low,
                &mut time,
                &mut comp,
                &mut next_comp,
                &mut edge_stack,
            );
        }
    }
    comp
}
pub fn count_bi_node_connected_components(n: usize, edges: &[(usize, usize)]) -> usize {
    bi_node_connected_components(n, edges)
        .iter()
        .max()
        .map(|m| (m + 1) as usize)
        .unwrap_or(0)
}
pub fn bi_node_connected(n: usize, edges: &[(usize, usize)]) -> bool {
    connected(n, edges)
        && !bi_node_connected_cut_nodes(n, edges).contains(&true)
}

/// Topological order (Kahn); `None` iff the digraph has a cycle.
pub fn topological_sort(n: usize, arcs: &[(usize, usize)]) -> Option<Vec<usize>> {
    let adj = directed_adj(n, arcs, false);
    let mut indeg = vec![0usize; n];
    for &(u, v) in arcs {
        if u < n && v < n {
            indeg[v] += 1;
        }
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|&x| indeg[x] == 0).collect();
    let mut out = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        out.push(u);
        for &w in &adj[u] {
            indeg[w] -= 1;
            if indeg[w] == 0 {
                queue.push_back(w);
            }
        }
    }
    if out.len() == n {
        Some(out)
    } else {
        None
    }
}
/// Like [`topological_sort`] but also returns the partial order reached.
pub fn checked_topological_sort(
    n: usize,
    arcs: &[(usize, usize)],
) -> (bool, Vec<usize>) {
    match topological_sort(n, arcs) {
        Some(order) => (true, order),
        None => (false, Vec::new()),
    }
}
pub fn dag(n: usize, arcs: &[(usize, usize)]) -> bool {
    topological_sort(n, arcs).is_some()
}
pub fn acyclic(n: usize, arcs: &[(usize, usize)]) -> bool {
    dag(n, arcs)
}
/// Undirected tree: connected and exactly `n-1` edges (loop-free).
pub fn tree(n: usize, edges: &[(usize, usize)]) -> bool {
    n >= 1 && edges.len() + 1 == n && connected(n, edges) && loop_free(edges)
}

/// Two-colouring; `None` iff not bipartite. Colours are 0/1.
pub fn bipartite_partitions(n: usize, edges: &[(usize, usize)]) -> Option<Vec<i64>> {
    let adj = undirected_adj(n, edges);
    let mut colour = vec![-1i64; n];
    for s in 0..n {
        if colour[s] >= 0 {
            continue;
        }
        colour[s] = 0;
        let mut queue = VecDeque::from([s]);
        while let Some(u) = queue.pop_front() {
            for &(w, _) in &adj[u] {
                if w == u {
                    return None;
                }
                if colour[w] < 0 {
                    colour[w] = 1 - colour[u];
                    queue.push_back(w);
                } else if colour[w] == colour[u] {
                    return None;
                }
            }
        }
    }
    Some(colour)
}
pub fn bipartite(n: usize, edges: &[(usize, usize)]) -> bool {
    bipartite_partitions(n, edges).is_some()
}

pub fn loop_free(edges: &[(usize, usize)]) -> bool {
    edges.iter().all(|&(u, v)| u != v)
}
pub fn parallel_free(edges: &[(usize, usize)]) -> bool {
    let mut seen: Vec<(usize, usize)> = edges
        .iter()
        .map(|&(u, v)| if u <= v { (u, v) } else { (v, u) })
        .collect();
    seen.sort_unstable();
    seen.windows(2).all(|w| w[0] != w[1])
}
pub fn simple_graph(edges: &[(usize, usize)]) -> bool {
    loop_free(edges) && parallel_free(edges)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn components_and_cuts() {
        // Triangle 0-1-2, bridge 2-3, tail 3-4.
        let e = [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4)];
        assert!(connected(5, &e));
        assert_eq!(count_connected_components(6, &e), 2);
        assert_eq!(
            bi_edge_connected_cut_edges(5, &e),
            vec![false, false, false, true, true]
        );
        assert_eq!(count_bi_edge_connected_components(5, &e), 3);
        assert_eq!(
            bi_node_connected_cut_nodes(5, &e),
            vec![false, false, true, true, false]
        );
        assert_eq!(count_bi_node_connected_components(5, &e), 3);
        assert!(!bi_node_connected(5, &e));
        assert!(bipartite(2, &[(0, 1)]));
        assert!(!bipartite(3, &[(0, 1), (1, 2), (2, 0)]));
        assert!(tree(3, &[(0, 1), (1, 2)]));
        assert!(simple_graph(&e));
        assert!(!parallel_free(&[(0, 1), (1, 0)]));
    }
    #[test]
    fn directed_checks() {
        let cycle = [(0, 1), (1, 2), (2, 0), (2, 3)];
        assert_eq!(count_strongly_connected_components(4, &cycle), 2);
        assert!(!strongly_connected(4, &cycle));
        assert_eq!(
            strongly_connected_cut_arcs(4, &cycle),
            vec![true, true, true, false]
        );
        assert!(dag(3, &[(0, 1), (1, 2)]));
        assert_eq!(
            topological_sort(3, &[(0, 1), (1, 2)]),
            Some(vec![0, 1, 2])
        );
        assert_eq!(topological_sort(2, &[(0, 1), (1, 0)]), None);
    }
}
