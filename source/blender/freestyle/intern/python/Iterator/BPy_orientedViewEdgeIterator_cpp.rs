//! Python binding for orientedViewEdgeIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_orientedViewEdgeIterator.cpp";
pub const ORIGINAL_LINES: u32 = 182;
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
    name: "orientedViewEdgeIterator", base: "Iterator", doc: "Iterator > orientedViewEdgeIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)"],
    methods: &["__init__"], getsets: &[GetSet { name: "object", writable: false }], registered_types: &["orientedViewEdgeIterator"] };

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
pub struct OrientedViewEdge { pub viewedge_id: u64, pub incoming: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrientedViewEdgeIterator { pub edges: Vec<OrientedViewEdge>,
    pub state: IterState }
impl OrientedViewEdgeIterator {
    pub fn init() -> Self { Self { state: IterState::new(false), ..Self::default() } }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_edges(edges: Vec<OrientedViewEdge>, reversed: bool) -> Self {
        Self { edges, state: IterState::new(reversed) }
    }
    pub fn iternext(&mut self) -> Result<&OrientedViewEdge, String> {
        let pos = self.state.advance(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn object(&self) -> Result<&OrientedViewEdge, String> {
        let pos = self.state.check_object(self.edges.len())?;
        Ok(&self.edges[pos])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ccw_iteration() {
        assert_eq!(TYPE_DESCRIPTOR.name, "orientedViewEdgeIterator");
        let mut it = OrientedViewEdgeIterator::init_edges(vec![
            OrientedViewEdge { viewedge_id: 1, incoming: true },
            OrientedViewEdge { viewedge_id: 2, incoming: false }], false);
        assert_eq!(it.iternext().unwrap().viewedge_id, 1);
        assert!(!it.iternext().unwrap().incoming);
        assert!(it.iternext().is_err());
    }
}
