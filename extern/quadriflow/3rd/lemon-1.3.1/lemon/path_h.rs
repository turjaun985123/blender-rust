//! Path containers: Path, SimplePath, ListPath, StaticPath, RevPath.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/path.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention. Arcs are
//! explicit records (id, source, target) instead of digraph handles.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/path.h";
pub const ORIGINAL_LINES: u32 = 1164;
pub const STATUS: &str = "written-partial: digraph template parameter, ArcIt iterator-invalidation semantics and BuildTag/RevPathTag trait machinery omitted; Path/SimplePath/ListPath/StaticPath containers with build/buildRev/splice/split/erase and RevPath view ported over explicit arc records";

/// One directed arc of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PathArc {
    pub id: usize,
    pub source: usize,
    pub target: usize,
}

impl PathArc {
    pub fn new(id: usize, source: usize, target: usize) -> Self {
        PathArc { id, source, target }
    }

    pub fn reversed(&self) -> PathArc {
        PathArc {
            id: self.id,
            source: self.target,
            target: self.source,
        }
    }
}

/// Shared read API of all path containers (upstream common interface).
pub trait PathLike {
    fn arcs(&self) -> &[PathArc];
    fn length(&self) -> usize {
        self.arcs().len()
    }
    fn empty(&self) -> bool {
        self.arcs().is_empty()
    }
    fn front(&self) -> Option<PathArc> {
        self.arcs().first().copied()
    }
    fn back(&self) -> Option<PathArc> {
        self.arcs().last().copied()
    }
    fn nth(&self, n: usize) -> Option<PathArc> {
        self.arcs().get(n).copied()
    }
    /// Start node of the path, if non-empty.
    fn source(&self) -> Option<usize> {
        self.front().map(|a| a.source)
    }
    /// End node of the path, if non-empty.
    fn target(&self) -> Option<usize> {
        self.back().map(|a| a.target)
    }
    /// True iff consecutive arcs connect head-to-tail.
    fn valid(&self) -> bool {
        self.arcs()
            .windows(2)
            .all(|w| w[0].target == w[1].source)
    }
    /// Nodes visited, in order (length = arcs + 1 when non-empty).
    fn nodes(&self) -> Vec<usize> {
        match self.front() {
            None => Vec::new(),
            Some(first) => {
                let mut out = vec![first.source];
                out.extend(self.arcs().iter().map(|a| a.target));
                out
            }
        }
    }
}

/// `Path`: vector-backed arc sequence, cheap append, O(n) prepend.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Path {
    arcs: Vec<PathArc>,
}

impl Path {
    pub fn new() -> Self {
        Path::default()
    }

    pub fn clear(&mut self) {
        self.arcs.clear();
    }

    pub fn reserve(&mut self, n: usize) {
        self.arcs.reserve(n);
    }

    pub fn add_back(&mut self, arc: PathArc) {
        self.arcs.push(arc);
    }

    pub fn add_front(&mut self, arc: PathArc) {
        self.arcs.insert(0, arc);
    }

    pub fn erase_back(&mut self) -> Option<PathArc> {
        self.arcs.pop()
    }

    pub fn erase_front(&mut self) -> Option<PathArc> {
        if self.arcs.is_empty() {
            None
        } else {
            Some(self.arcs.remove(0))
        }
    }

    /// Replace contents with the given arc sequence (upstream build).
    pub fn build<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) {
        self.arcs = arcs.into_iter().collect();
    }

    /// Build from arcs given in reverse order (upstream buildRev,
    /// used when walking predecessor links from target to source).
    pub fn build_rev<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) {
        self.arcs = arcs.into_iter().collect();
        self.arcs.reverse();
    }

    pub fn reverse(&mut self) {
        self.arcs.reverse();
        for a in &mut self.arcs {
            *a = a.reversed();
        }
    }
}

impl PathLike for Path {
    fn arcs(&self) -> &[PathArc] {
        &self.arcs
    }
}

/// `SimplePath`: like `Path`, but maintains the invariant that no
/// node repeats; `add_back`/`add_front` report rejection instead of
/// breaking simplicity. (Upstream leaves the check to `check()`.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimplePath {
    arcs: Vec<PathArc>,
}

impl SimplePath {
    pub fn new() -> Self {
        SimplePath::default()
    }

    pub fn clear(&mut self) {
        self.arcs.clear();
    }

    fn contains_node(&self, node: usize) -> bool {
        self.nodes().contains(&node)
    }

    /// Append if it keeps the path simple and connected.
    pub fn add_back(&mut self, arc: PathArc) -> bool {
        if let Some(last) = self.arcs.last() {
            if last.target != arc.source || self.contains_node(arc.target) {
                return false;
            }
        }
        self.arcs.push(arc);
        true
    }

    pub fn add_front(&mut self, arc: PathArc) -> bool {
        if let Some(first) = self.arcs.first() {
            if arc.target != first.source || self.contains_node(arc.source) {
                return false;
            }
        }
        self.arcs.insert(0, arc);
        true
    }

    pub fn erase_back(&mut self) -> Option<PathArc> {
        self.arcs.pop()
    }

    pub fn erase_front(&mut self) -> Option<PathArc> {
        if self.arcs.is_empty() {
            None
        } else {
            Some(self.arcs.remove(0))
        }
    }

    pub fn build<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) -> bool {
        self.clear();
        arcs.into_iter().all(|a| self.add_back(a))
    }

    pub fn build_rev<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) -> bool {
        let mut v: Vec<PathArc> = arcs.into_iter().collect();
        v.reverse();
        self.build(v)
    }

    /// Upstream `check()`: connected and no repeated node.
    pub fn check(&self) -> bool {
        if !self.valid() {
            return false;
        }
        let nodes = self.nodes();
        let mut seen = std::collections::HashSet::new();
        nodes.iter().all(|n| seen.insert(*n))
    }
}

impl PathLike for SimplePath {
    fn arcs(&self) -> &[PathArc] {
        &self.arcs
    }
}

/// `ListPath`: supports splice/split/erase in the middle (upstream
/// intrusive list; here a vector with the same observable semantics,
/// positions addressed by index).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListPath {
    arcs: Vec<PathArc>,
}

impl ListPath {
    pub fn new() -> Self {
        ListPath::default()
    }

    pub fn clear(&mut self) {
        self.arcs.clear();
    }

    pub fn add_back(&mut self, arc: PathArc) {
        self.arcs.push(arc);
    }

    pub fn add_front(&mut self, arc: PathArc) {
        self.arcs.insert(0, arc);
    }

    pub fn erase_back(&mut self) -> Option<PathArc> {
        self.arcs.pop()
    }

    pub fn erase_front(&mut self) -> Option<PathArc> {
        if self.arcs.is_empty() {
            None
        } else {
            Some(self.arcs.remove(0))
        }
    }

    /// Erase the arc at position `pos`.
    pub fn erase(&mut self, pos: usize) -> Option<PathArc> {
        if pos < self.arcs.len() {
            Some(self.arcs.remove(pos))
        } else {
            None
        }
    }

    /// Insert `other`'s arcs at position `pos`, draining `other`
    /// (upstream splice).
    pub fn splice(&mut self, pos: usize, other: &mut ListPath) {
        let tail: Vec<PathArc> = self.arcs.drain(pos..).collect();
        self.arcs.extend(other.arcs.drain(..));
        self.arcs.extend(tail);
    }

    /// Split at position `pos`: self keeps [0, pos), the returned
    /// path takes [pos, len). Upstream split.
    pub fn split(&mut self, pos: usize) -> ListPath {
        ListPath {
            arcs: self.arcs.drain(pos..).collect(),
        }
    }

    pub fn build<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) {
        self.arcs = arcs.into_iter().collect();
    }

    pub fn build_rev<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) {
        self.arcs = arcs.into_iter().collect();
        self.arcs.reverse();
    }
}

impl PathLike for ListPath {
    fn arcs(&self) -> &[PathArc] {
        &self.arcs
    }
}

/// `StaticPath`: immutable arc sequence fixed at build time; only
/// read access plus rebuild (upstream stores a plain vector and
/// forbids incremental edits).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaticPath {
    arcs: Vec<PathArc>,
}

impl StaticPath {
    pub fn new() -> Self {
        StaticPath::default()
    }

    pub fn build<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) {
        self.arcs = arcs.into_iter().collect();
    }

    pub fn build_rev<I: IntoIterator<Item = PathArc>>(&mut self, arcs: I) {
        self.arcs = arcs.into_iter().collect();
        self.arcs.reverse();
    }

    pub fn clear(&mut self) {
        self.arcs.clear();
    }
}

impl PathLike for StaticPath {
    fn arcs(&self) -> &[PathArc] {
        &self.arcs
    }
}

/// `RevPath`: reversed view of another path — arcs in reverse order
/// with endpoints swapped, materialized on construction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RevPath {
    arcs: Vec<PathArc>,
}

impl RevPath {
    pub fn new<P: PathLike>(path: &P) -> Self {
        RevPath {
            arcs: path.arcs().iter().rev().map(|a| a.reversed()).collect(),
        }
    }
}

impl PathLike for RevPath {
    fn arcs(&self) -> &[PathArc] {
        &self.arcs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc(id: usize, s: usize, t: usize) -> PathArc {
        PathArc::new(id, s, t)
    }

    #[test]
    fn path_build_and_rev() {
        let mut p = Path::new();
        p.build([arc(0, 0, 1), arc(1, 1, 2), arc(2, 2, 3)]);
        assert_eq!(p.length(), 3);
        assert_eq!(p.source(), Some(0));
        assert_eq!(p.target(), Some(3));
        assert!(p.valid());
        assert_eq!(p.nodes(), vec![0, 1, 2, 3]);
        let mut q = Path::new();
        q.build_rev([arc(2, 2, 3), arc(1, 1, 2), arc(0, 0, 1)]);
        assert_eq!(p, q);
        let r = RevPath::new(&p);
        assert_eq!(r.source(), Some(3));
        assert_eq!(r.target(), Some(0));
        assert!(r.valid());
    }

    #[test]
    fn simple_path_rejects_cycle() {
        let mut p = SimplePath::new();
        assert!(p.add_back(arc(0, 0, 1)));
        assert!(p.add_back(arc(1, 1, 2)));
        assert!(!p.add_back(arc(2, 2, 0)), "would repeat node 0");
        assert!(!p.add_back(arc(3, 5, 6)), "disconnected");
        assert!(p.check());
        assert_eq!(p.erase_back().unwrap().id, 1);
    }

    #[test]
    fn list_path_splice_split() {
        let mut a = ListPath::new();
        a.build([arc(0, 0, 1), arc(3, 3, 4)]);
        let mut b = ListPath::new();
        b.build([arc(1, 1, 2), arc(2, 2, 3)]);
        a.splice(1, &mut b);
        assert!(b.empty());
        assert_eq!(a.length(), 4);
        assert!(a.valid());
        let tail = a.split(2);
        assert_eq!(a.target(), Some(2));
        assert_eq!(tail.source(), Some(2));
        assert_eq!(a.erase(0).unwrap().id, 0);
    }

    #[test]
    fn static_path_reads() {
        let mut s = StaticPath::new();
        assert!(s.empty());
        s.build_rev([arc(1, 1, 2), arc(0, 0, 1)]);
        assert_eq!(s.front().unwrap().id, 0);
        assert_eq!(s.nth(1).unwrap().id, 1);
        assert_eq!(s.back().unwrap().target, 2);
    }
}
