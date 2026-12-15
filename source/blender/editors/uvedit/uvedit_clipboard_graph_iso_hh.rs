//! Rust equivalent of upstream
//! `source/blender/editors/uvedit/uvedit_clipboard_graph_iso.hh`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_clipboard_graph_iso.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

/// Thin graph representation used for maximum-common-subgraph search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphIso {
    pub n: usize,
    pub adjmat: Vec<Vec<u8>>,
    pub label: Vec<u32>,
    pub degree: Vec<u32>,
}
impl GraphIso {
    pub fn new(n: usize) -> Self {
        Self { n, adjmat: vec![vec![0; n]; n], label: vec![0; n], degree: vec![0; n] }
    }
    pub fn add_edge(&mut self, v: usize, w: usize) {
        if v < self.n && w < self.n {
            self.adjmat[v][w] = 1;
            self.adjmat[w][v] = 1;
        }
    }
    pub fn calculate_degrees(&mut self) {
        for i in 0..self.n {
            self.degree[i] = self.adjmat[i].iter().map(|x| *x as u32).sum();
        }
    }
    /// Copy with vertices reordered by descending degree (labels follow).
    pub fn sort_vertices_by_degree(&self) -> GraphIso {
        let mut order: Vec<usize> = (0..self.n).collect();
        let degrees: Vec<u32> = (0..self.n)
            .map(|i| self.adjmat[i].iter().map(|x| *x as u32).sum()).collect();
        order.sort_by(|a, b| degrees[*b].cmp(&degrees[*a]).then(a.cmp(b)));
        let mut out = GraphIso::new(self.n);
        for (new_i, old_i) in order.iter().enumerate() {
            out.label[new_i] = self.label[*old_i];
            out.degree[new_i] = degrees[*old_i];
            for (new_j, old_j) in order.iter().enumerate() {
                out.adjmat[new_i][new_j] = self.adjmat[*old_i][*old_j];
            }
        }
        out
    }
}
/// Signature of the maximum-common-subgraph search (implemented in the
/// companion .cc conversion): returns (found, solution pairs, abandoned).
pub type MaximumCommonSubgraphFn =
    fn(&GraphIso, &GraphIso) -> (bool, Vec<[i32; 2]>, bool);
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn graph_basics() {
        let mut g = GraphIso::new(3);
        g.add_edge(0, 1); g.add_edge(0, 2);
        g.label = vec![10, 20, 30];
        g.calculate_degrees();
        assert_eq!(g.degree, vec![2, 1, 1]);
        let s = g.sort_vertices_by_degree();
        assert_eq!(s.label[0], 10);
        assert_eq!(s.degree[0], 2);
    }
}
