//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/path.h`
//! (LEMON 1.3.1, EGRES; Boost Software License 1.0, see upstream LICENSE).
//! Reimplemented in Rust; no verbatim C++.
//!
//! The path concept (ordered arc sequence, forward iteration) and the
//! path-dumper concept (arcs recovered by walking a predecessor map
//! backwards, hence reverse iteration). Arcs are plain indices.

pub const ORIGINAL_PATH: &str =
    "extern/quadriflow/3rd/lemon-1.3.1/lemon/concepts/path.h";
pub const ORIGINAL_LINES: u32 = 312;
pub const STATUS: &str =
    "written-partial: C++ concept-check template machinery (Constraints/checkConcept, RevPathTag) replaced by Rust traits";

pub trait PathConcept {
    fn length(&self) -> usize;
    fn empty(&self) -> bool {
        self.length() == 0
    }
    fn clear(&mut self);
    fn arcs(&self) -> Vec<usize>;
    fn arc_it(&self) -> PathArcIt {
        PathArcIt::new(self.arcs())
    }
}

#[derive(Clone, Debug)]
pub struct PathArcIt {
    arcs: Vec<usize>,
    pos: usize,
}
impl PathArcIt {
    pub fn new(arcs: Vec<usize>) -> Self {
        Self { arcs, pos: 0 }
    }
    pub fn invalid() -> Self {
        Self::new(Vec::new())
    }
    pub fn current(&self) -> Option<usize> {
        self.arcs.get(self.pos).copied()
    }
    pub fn advance(&mut self) -> Option<usize> {
        self.pos += 1;
        self.current()
    }
}
impl Iterator for PathArcIt {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        let c = self.current();
        self.pos += 1;
        c
    }
}
pub type RevArcIt = PathArcIt;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Path {
    arcs: Vec<usize>,
}
impl Path {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_arcs(arcs: Vec<usize>) -> Self {
        Self { arcs }
    }
    pub fn add_back(&mut self, arc: usize) {
        self.arcs.push(arc);
    }
    pub fn add_front(&mut self, arc: usize) {
        self.arcs.insert(0, arc);
    }
    pub fn erase_front(&mut self) -> Option<usize> {
        if self.arcs.is_empty() {
            None
        } else {
            Some(self.arcs.remove(0))
        }
    }
    pub fn erase_back(&mut self) -> Option<usize> {
        self.arcs.pop()
    }
    pub fn front(&self) -> Option<usize> {
        self.arcs.first().copied()
    }
    pub fn back(&self) -> Option<usize> {
        self.arcs.last().copied()
    }
    pub fn nth(&self, i: usize) -> Option<usize> {
        self.arcs.get(i).copied()
    }
    pub fn append(&mut self, other: &Path) {
        self.arcs.extend_from_slice(&other.arcs);
    }
    /// Nodes visited given arc endpoints; `None` if arcs don't chain.
    pub fn nodes(&self, ends: &[(usize, usize)]) -> Option<Vec<usize>> {
        let mut out = Vec::with_capacity(self.arcs.len() + 1);
        for (i, &a) in self.arcs.iter().enumerate() {
            let (s, t) = *ends.get(a)?;
            if i == 0 {
                out.push(s);
            } else if *out.last()? != s {
                return None;
            }
            out.push(t);
        }
        Some(out)
    }
    pub fn is_continuous(&self, ends: &[(usize, usize)]) -> bool {
        self.nodes(ends).is_some()
    }
    pub fn cost(&self, costs: &[i64]) -> i64 {
        self.arcs
            .iter()
            .map(|&a| costs.get(a).copied().unwrap_or(0))
            .sum()
    }
}
impl PathConcept for Path {
    fn length(&self) -> usize {
        self.arcs.len()
    }
    fn clear(&mut self) {
        self.arcs.clear();
    }
    fn arcs(&self) -> Vec<usize> {
        self.arcs.clone()
    }
}

/// Path dumper: reconstructs a path from a predecessor-arc map
/// (`pred[node]` = arc entering `node`, `None` at the root).
#[derive(Clone, Debug)]
pub struct PathDumper {
    arcs_rev: Vec<usize>,
}
impl PathDumper {
    pub fn new(target: usize, pred: &[Option<usize>], ends: &[(usize, usize)]) -> Self {
        let mut arcs_rev = Vec::new();
        let mut node = target;
        let mut seen = vec![false; pred.len()];
        while node < pred.len() && !seen[node] {
            seen[node] = true;
            match pred[node] {
                Some(a) if a < ends.len() && ends[a].1 == node => {
                    arcs_rev.push(a);
                    node = ends[a].0;
                }
                _ => break,
            }
        }
        Self { arcs_rev }
    }
    pub fn length(&self) -> usize {
        self.arcs_rev.len()
    }
    pub fn empty(&self) -> bool {
        self.arcs_rev.is_empty()
    }
    pub fn rev_arc_it(&self) -> RevArcIt {
        PathArcIt::new(self.arcs_rev.clone())
    }
    pub fn to_path(&self) -> Path {
        Path::from_arcs(self.arcs_rev.iter().rev().copied().collect())
    }
}
impl PathConcept for PathDumper {
    fn length(&self) -> usize {
        self.arcs_rev.len()
    }
    fn clear(&mut self) {
        self.arcs_rev.clear();
    }
    fn arcs(&self) -> Vec<usize> {
        self.arcs_rev.iter().rev().copied().collect()
    }
}

pub fn check_path<P: PathConcept>(p: &P) -> bool {
    p.arc_it().count() == p.length() && p.arcs().len() == p.length()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_and_dumper() {
        let ends = [(0, 1), (1, 2), (2, 3)];
        let mut p = Path::new();
        p.add_back(1);
        p.add_front(0);
        p.add_back(2);
        assert_eq!(p.length(), 3);
        assert_eq!(p.nodes(&ends), Some(vec![0, 1, 2, 3]));
        assert_eq!(p.cost(&[5, 6, 7]), 18);
        assert!(check_path(&p));
        let pred = vec![None, Some(0), Some(1), Some(2)];
        let d = PathDumper::new(3, &pred, &ends);
        assert_eq!(d.rev_arc_it().collect::<Vec<_>>(), vec![2, 1, 0]);
        assert_eq!(d.to_path(), p);
        p.clear();
        assert!(p.empty());
    }
}
