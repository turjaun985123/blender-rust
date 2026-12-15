//! Python binding for ChainPredicateIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_ChainPredicateIterator.cpp";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str,
    pub flags: u32, pub init_overloads: &'static [&'static str], pub methods: &'static [&'static str],
    pub getsets: &'static [GetSet], pub registered_types: &'static [&'static str] }
/// Py_TPFLAGS_BASETYPE (Py_TPFLAGS_DEFAULT is 0); every type here sets both.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;

pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "ChainPredicateIterator", base: "ChainingIterator", doc: "freestyle.types.Iterator >",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(brother)", "__init__(upred, bpred, restrict_to_selection=True, restrict_to_unvisited=True, begin=None, orientation=True)"],
    methods: &["__init__"], getsets: &[], registered_types: &["ChainPredicateIterator"] };

/// Shared iterator state: upstream `at_start`/`reversed` bookkeeping for
/// Python `next()` semantics over the stand-in item list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IterState { pub index: usize, pub reversed: bool, pub at_start: bool }
impl IterState {
    pub fn new(reversed: bool) -> Self { Self { index: 0, reversed, at_start: true } }
    /// Advance; Err("iteration has stopped") past the end (StopIteration).
    pub fn advance(&mut self, len: usize) -> Result<usize, String> {
        if self.at_start {
            self.at_start = false;
            if len == 0 { return Err("iteration has stopped".to_string()); }
            return Ok(self.position(len));
        }
        if self.index + 1 >= len { return Err("iteration has stopped".to_string()); }
        self.index += 1;
        Ok(self.position(len))
    }
    pub fn position(&self, len: usize) -> usize {
        if self.reversed && len > 0 { len - 1 - self.index.min(len - 1) } else { self.index }
    }
    pub fn at_last(&self, len: usize) -> bool { len == 0 || self.index + 1 >= len }
    pub fn check_object(&self, len: usize) -> Result<usize, String> {
        if len == 0 || self.index >= len {
            Err("iteration has stopped".to_string())
        } else { Ok(self.position(len)) }
    }
}
/// `check_begin` converter: begin must be a ViewEdge or None.
pub fn check_begin(value_type: &str, viewedge_id: Option<u64>) -> Result<Option<u64>, String> {
    match value_type {
        "ViewEdge" => Ok(viewedge_id),
        "NoneType" => Ok(None),
        _ => Err("invalid argument(s)".to_string()),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainEdge { pub viewedge_id: u64, pub selected: bool, pub visited: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainPredicateIterator { pub edges: Vec<ChainEdge>, pub state: IterState,
    pub upred_name: String, pub bpred_name: String,
    pub restrict_to_selection: bool, pub restrict_to_unvisited: bool,
    pub begin: Option<u64>, pub orientation: bool }
impl ChainPredicateIterator {
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    /// Constructor stores the unary/binary predicate objects (kept by
    /// name in this stand-in; upstream keeps PyObject references and
    /// decrefs them in dealloc).
    pub fn init(upred_name: impl Into<String>, bpred_name: impl Into<String>,
                restrict_to_selection: bool, restrict_to_unvisited: bool,
                begin: Option<u64>, orientation: bool) -> Self {
        Self { upred_name: upred_name.into(), bpred_name: bpred_name.into(),
               restrict_to_selection, restrict_to_unvisited, begin, orientation,
               state: IterState::new(false), ..Self::default() }
    }
    /// Chaining step: keep edges passing selection/visited restrictions
    /// and both predicates (unary on the edge, binary on the pair).
    pub fn collect<U, B>(&mut self, candidates: Vec<ChainEdge>,
                         mut upred: U, mut bpred: B)
    where U: FnMut(&ChainEdge) -> bool, B: FnMut(&ChainEdge, &ChainEdge) -> bool {
        let mut kept: Vec<ChainEdge> = Vec::new();
        for e in candidates {
            if self.restrict_to_selection && !e.selected { continue; }
            if self.restrict_to_unvisited && e.visited { continue; }
            if !upred(&e) { continue; }
            if let Some(prev) = kept.last() { if !bpred(prev, &e) { continue; } }
            kept.push(e);
        }
        self.edges = kept;
        self.state = IterState::new(false);
    }
    pub fn iternext(&mut self) -> Result<&ChainEdge, String> {
        let pos = self.state.advance(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn object(&self) -> Result<&ChainEdge, String> {
        let pos = self.state.check_object(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn dealloc(&mut self) {
        self.upred_name.clear(); self.bpred_name.clear(); self.edges.clear();
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn predicate_chaining() {
        assert_eq!(TYPE_DESCRIPTOR.base, "ChainingIterator");
        let mut it = ChainPredicateIterator::init("up", "bp", true, true, None, true);
        let cands = (1..=4u64).map(|i| ChainEdge { viewedge_id: i,
            selected: true, visited: i == 4 }).collect();
        it.collect(cands, |e| e.viewedge_id % 2 == 1, |_, _| true);
        assert_eq!(it.edges.len(), 2);
        assert_eq!(it.iternext().unwrap().viewedge_id, 1);
        it.dealloc();
        assert!(it.upred_name.is_empty());
    }
}
