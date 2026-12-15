//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/path_dump.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Reconstructs paths from predecessor maps (Dijkstra/BFS style) over
//! plain node/arc indices: pred[node] = arc entering node, -1 = none.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/path_dump.h";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: template graph/path types replaced by plain index slices";
/// Arc endpoints: arcs[a] = (source, target).
pub type ArcEnds = [(usize, usize)];
/// Walk predecessors from target back to source; None if broken/cyclic.
fn walk(pred: &[i32], arcs: &ArcEnds, source: usize, target: usize) -> Option<Vec<usize>> {
    let mut rev = Vec::new();
    let mut cur = target;
    let mut guard = pred.len() + arcs.len() + 1;
    while cur != source {
        if guard == 0 { return None; }
        guard -= 1;
        let a = *pred.get(cur)?;
        if a < 0 || a as usize >= arcs.len() { return None; }
        let (s, t) = arcs[a as usize];
        if t != cur { return None; }
        rev.push(a as usize);
        cur = s;
    }
    rev.reverse();
    Some(rev)
}
/// Original PredMapPath: path dumped from a predecessor arc map.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PredMapPath { arcs: Vec<usize> }
impl PredMapPath {
    pub fn new(pred: &[i32], arcs: &ArcEnds, source: usize, target: usize) -> Option<Self> {
        walk(pred, arcs, source, target).map(|arcs| Self { arcs })
    }
    pub fn empty() -> Self { Self { arcs: Vec::new() } }
    pub fn length(&self) -> usize { self.arcs.len() }
    pub fn is_empty(&self) -> bool { self.arcs.is_empty() }
    pub fn arc(&self, i: usize) -> usize { self.arcs[i] }
    pub fn arcs(&self) -> &[usize] { &self.arcs }
    pub fn clear(&mut self) { self.arcs.clear(); }
    /// Node sequence source..=target given arc endpoints.
    pub fn nodes(&self, arcs: &ArcEnds, source: usize) -> Vec<usize> {
        let mut out = vec![source];
        for &a in &self.arcs { out.push(arcs[a].1); }
        out
    }
    pub fn rev_arc_it(&self) -> RevArcIt<'_> { RevArcIt { arcs: &self.arcs, pos: self.arcs.len() } }
}
/// Reverse arc iterator (original RevArcIt).
#[derive(Debug, Clone)]
pub struct RevArcIt<'a> { arcs: &'a [usize], pos: usize }
impl Iterator for RevArcIt<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.pos == 0 { None } else { self.pos -= 1; Some(self.arcs[self.pos]) }
    }
}
/// Original PredMatrixMapPath: pred matrix pred[source][node] (row-major,
/// n x n), path for a specific source/target pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PredMatrixMapPath { path: PredMapPath, source: usize, target: usize }
impl PredMatrixMapPath {
    pub fn new(pred_matrix: &[i32], n: usize, arcs: &ArcEnds, source: usize, target: usize) -> Option<Self> {
        if source >= n || target >= n || pred_matrix.len() < n * n { return None; }
        let row = &pred_matrix[source * n..(source + 1) * n];
        PredMapPath::new(row, arcs, source, target)
            .map(|path| Self { path, source, target })
    }
    pub fn length(&self) -> usize { self.path.length() }
    pub fn arcs(&self) -> &[usize] { self.path.arcs() }
    pub fn source(&self) -> usize { self.source }
    pub fn target(&self) -> usize { self.target }
    pub fn rev_arc_it(&self) -> RevArcIt<'_> { self.path.rev_arc_it() }
}
/// All-pairs dump helper: paths from one source to every reachable node.
pub fn dump_all(pred: &[i32], arcs: &ArcEnds, source: usize, n: usize) -> Vec<Option<PredMapPath>> {
    (0..n).map(|t| PredMapPath::new(pred, arcs, source, t)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconstructs_path() {
        // 0->1 (a0), 1->2 (a1), 0->2 (a2); pred chooses a0,a1
        let arcs = [(0,1),(1,2),(0,2)];
        let pred = [-1, 0, 1];
        let p = PredMapPath::new(&pred, &arcs, 0, 2).unwrap();
        assert_eq!(p.arcs(), &[0, 1]);
        assert_eq!(p.nodes(&arcs, 0), vec![0, 1, 2]);
        assert_eq!(p.rev_arc_it().collect::<Vec<_>>(), vec![1, 0]);
        assert!(PredMapPath::new(&[-1,-1,-1], &arcs, 0, 2).is_none());
        let mut mat = vec![-1; 9];
        mat[0..3].copy_from_slice(&pred);
        let mp = PredMatrixMapPath::new(&mat, 3, &arcs, 0, 2).unwrap();
        assert_eq!(mp.length(), 2);
    }
}
