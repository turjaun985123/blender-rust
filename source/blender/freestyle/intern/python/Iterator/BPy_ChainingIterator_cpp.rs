//! Python binding for ChainingIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_ChainingIterator.cpp";
pub const ORIGINAL_LINES: u32 = 324;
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
    name: "ChainingIterator", base: "ViewEdgeIterator", doc: "Iterator > ViewEdgeIterator > ChainingIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(brother)", "__init__(restrict_to_selection=True, restrict_to_unvisited=True, begin=None, orientation=True)"],
    methods: &["init", "traverse", "__init__"], getsets: &[GetSet { name: "object", writable: false }, GetSet { name: "next_vertex", writable: false }, GetSet { name: "is_incrementing", writable: false }], registered_types: &["ChainingIterator"] };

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
pub struct ChainEdge { pub viewedge_id: u64, pub next_vertex_id: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainingIterator { pub edges: Vec<ChainEdge>, pub state: IterState,
    pub restrict_to_selection: bool, pub restrict_to_unvisited: bool,
    pub begin: Option<u64>, pub orientation: bool, pub overridden: bool }
impl ChainingIterator {
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init(restrict_to_selection: bool, restrict_to_unvisited: bool,
                begin: Option<u64>, orientation: bool) -> Self {
        Self { restrict_to_selection, restrict_to_unvisited, begin, orientation,
               state: IterState::new(false), ..Self::default() }
    }
    /// `init()` is virtual upstream: exact-type instances fail.
    pub fn init_method(&self) -> Result<(), String> {
        if self.overridden { Ok(()) }
        else { Err("init() method not properly overridden".to_string()) }
    }
    /// `traverse(it)` is virtual upstream: exact-type instances fail;
    /// a subclass returns the next edge id for the adjacency iterator.
    pub fn traverse<F>(&self, adjacency_edge_id: u64, mut f: F) -> Result<u64, String>
    where F: FnMut(u64) -> Result<u64, String> {
        if !self.overridden {
            return Err("traverse() method not properly overridden".to_string());
        }
        f(adjacency_edge_id)
    }
    pub fn object(&self) -> Result<&ChainEdge, String> {
        let pos = self.state.check_object(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn next_vertex(&self) -> Result<u64, String> {
        Ok(self.object()?.next_vertex_id)
    }
    pub fn is_incrementing(&self) -> bool { self.orientation }
    pub fn iternext(&mut self) -> Result<&ChainEdge, String> {
        let pos = self.state.advance(self.edges.len())?;
        Ok(&self.edges[pos])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn virtual_methods() {
        assert_eq!(TYPE_DESCRIPTOR.base, "ViewEdgeIterator");
        let mut it = ChainingIterator::init(true, true, None, true);
        assert!(it.init_method().is_err());
        assert!(it.traverse(1, |id| Ok(id + 1)).is_err());
        it.overridden = true;
        assert!(it.init_method().is_ok());
        assert_eq!(it.traverse(1, |id| Ok(id + 1)).unwrap(), 2);
        assert!(it.is_incrementing());
    }
}
