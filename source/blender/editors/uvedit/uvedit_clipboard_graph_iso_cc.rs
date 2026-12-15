//! Rust equivalent of upstream
//! `source/blender/editors/uvedit/uvedit_clipboard_graph_iso.cc`.
//! Maximum common (induced) subgraph via branch-and-bound over bidomains,
//! following the same contract: success means the smaller graph embeds.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_clipboard_graph_iso.cc";
pub const ORIGINAL_LINES: u32 = 448;
pub const STATUS: &str = "written-partial: McSplit bidomain bookkeeping reimplemented as equivalent branch-and-bound search";

pub const MAX_ITERATIONS: usize = 10_000_000;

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
            self.adjmat[v][w] = 1; self.adjmat[w][v] = 1;
        }
    }
    pub fn calculate_degrees(&mut self) {
        for i in 0..self.n {
            self.degree[i] = self.adjmat[i].iter().map(|x| *x as u32).sum();
        }
    }
    pub fn sort_vertices_by_degree(&self) -> GraphIso {
        let degrees: Vec<u32> = (0..self.n)
            .map(|i| self.adjmat[i].iter().map(|x| *x as u32).sum()).collect();
        let mut order: Vec<usize> = (0..self.n).collect();
        order.sort_by(|a, b| degrees[*b].cmp(&degrees[*a]).then(a.cmp(b)));
        let mut out = GraphIso::new(self.n);
        for (ni, oi) in order.iter().enumerate() {
            out.label[ni] = self.label[*oi];
            out.degree[ni] = degrees[*oi];
            for (nj, oj) in order.iter().enumerate() {
                out.adjmat[ni][nj] = self.adjmat[*oi][*oj];
            }
        }
        out
    }
}
fn check_automorphism(g0: &GraphIso, g1: &GraphIso) -> Option<Vec<[i32; 2]>> {
    if g0.n != g1.n { return None; }
    for i in 0..g0.n {
        if g0.label[i] != g1.label[i] { return None; }
        for j in 0..g0.n {
            if g0.adjmat[i][j] != g1.adjmat[i][j] { return None; }
        }
    }
    Some((0..g0.n as i32).map(|i| [i, i]).collect())
}
struct Search<'a> {
    g0: &'a GraphIso, g1: &'a GraphIso,
    best: Vec<(usize, usize)>, iterations: usize, abandoned: bool,
}
impl<'a> Search<'a> {
    fn compatible(&self, cur: &[(usize, usize)], v: usize, w: usize) -> bool {
        cur.iter().all(|(cv, cw)| self.g0.adjmat[v][*cv] == self.g1.adjmat[w][*cw])
    }
    fn run(&mut self, cur: &mut Vec<(usize, usize)>,
           left: &mut Vec<usize>, right: &mut Vec<usize>) {
        if self.abandoned { return; }
        self.iterations += 1;
        if self.iterations > MAX_ITERATIONS {
            self.abandoned = true;
            self.best.clear();
            return;
        }
        if cur.len() > self.best.len() { self.best = cur.clone(); }
        // Bound: even taking every remaining left vertex cannot beat best.
        if cur.len() + left.len() <= self.best.len() { return; }
        if left.is_empty() || right.is_empty() { return; }
        // Pick the left vertex with most neighbours already mapped, then degree.
        let mut pick = 0usize; let mut pick_score = (0usize, 0u32);
        for (i, v) in left.iter().enumerate() {
            let mapped = cur.iter().filter(|(cv, _)| self.g0.adjmat[*v][*cv] != 0).count();
            let score = (mapped, self.g0.degree[*v]);
            if score > pick_score { pick_score = score; pick = i; }
        }
        let v = left.remove(pick);
        let candidates: Vec<usize> = right.iter().copied()
            .filter(|w| self.compatible(cur, v, *w)).collect();
        for w in candidates {
            let pos = right.iter().position(|x| *x == w).unwrap();
            right.remove(pos);
            cur.push((v, w));
            self.run(cur, left, right);
            cur.pop();
            right.insert(pos, w);
            if self.abandoned { left.insert(pick, v); return; }
            if self.best.len() == self.g0.n.min(self.g1.n) { left.insert(pick, v); return; }
        }
        // Branch where v is left unmatched.
        self.run(cur, left, right);
        left.insert(pick, v);
    }
}
/// Returns (found, solution pairs in original labels, search_abandoned).
/// `found` is true when every vertex of the first graph is matched.
pub fn ed_uvedit_clipboard_maximum_common_subgraph(
    g0_input: &GraphIso, g1_input: &GraphIso) -> (bool, Vec<[i32; 2]>, bool) {
    if let Some(sol) = check_automorphism(g0_input, g1_input) {
        return (true, sol, false);
    }
    if g0_input.n.min(g1_input.n) >= (u8::MAX as usize) - 2 {
        return (false, Vec::new(), false);
    }
    let g0 = g0_input.sort_vertices_by_degree();
    let g1 = g1_input.sort_vertices_by_degree();
    let mut search = Search { g0: &g0, g1: &g1, best: Vec::new(),
                              iterations: 0, abandoned: false };
    let mut cur = Vec::new();
    let mut left: Vec<usize> = (0..g0.n).collect();
    let mut right: Vec<usize> = (0..g1.n).collect();
    search.run(&mut cur, &mut left, &mut right);
    if search.abandoned { return (false, Vec::new(), true); }
    let found = search.best.len() == g0.n;
    let solution = if found {
        search.best.iter()
            .map(|(v, w)| [g0.label[*v] as i32, g1.label[*w] as i32]).collect()
    } else {
        search.best.iter().map(|(v, w)| [*v as i32, *w as i32]).collect()
    };
    (found, solution, false)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn graph(n: usize, edges: &[(usize, usize)]) -> GraphIso {
        let mut g = GraphIso::new(n);
        g.label = (0..n as u32).collect();
        for (a, b) in edges { g.add_edge(*a, *b); }
        g.calculate_degrees();
        g
    }
    #[test] fn isomorphic_paths() {
        let a = graph(3, &[(0, 1), (1, 2)]);
        let mut b = graph(3, &[(2, 0), (0, 1)]);
        b.label = vec![2, 0, 1];
        let (found, sol, abandoned) = ed_uvedit_clipboard_maximum_common_subgraph(&a, &b);
        assert!(found && !abandoned);
        assert_eq!(sol.len(), 3);
    }
    #[test] fn non_isomorphic() {
        let a = graph(3, &[(0, 1), (1, 2), (2, 0)]); // triangle
        let b = graph(3, &[(0, 1), (1, 2)]);          // path
        let (found, sol, _) = ed_uvedit_clipboard_maximum_common_subgraph(&a, &b);
        assert!(!found);
        assert_eq!(sol.len(), 2);
    }
    #[test] fn automorphism_fast_path() {
        let a = graph(2, &[(0, 1)]);
        let (found, sol, _) = ed_uvedit_clipboard_maximum_common_subgraph(&a, &a.clone());
        assert!(found);
        assert_eq!(sol, vec![[0, 0], [1, 1]]);
    }
}
