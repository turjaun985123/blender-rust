//! Python binding for AdjacencyIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_AdjacencyIterator.cpp";
pub const ORIGINAL_LINES: u32 = 228;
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
    name: "AdjacencyIterator", base: "Iterator", doc: "Iterator > AdjacencyIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(vertex, restrict_to_selection=True, restrict_to_unvisited=True)"],
    methods: &["__init__"], getsets: &[GetSet { name: "is_incoming", writable: false }, GetSet { name: "object", writable: false }], registered_types: &["AdjacencyIterator"] };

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
pub struct AdjacentEdge { pub viewedge_id: u64, pub is_incoming: bool,
    pub selected: bool, pub visited: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdjacencyIterator { pub edges: Vec<AdjacentEdge>, pub state: IterState,
    pub restrict_to_selection: bool, pub restrict_to_unvisited: bool }
impl AdjacencyIterator {
    pub fn init() -> Self { Self { state: IterState::new(false),
        restrict_to_selection: true, restrict_to_unvisited: true, ..Self::default() } }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_vertex(edges: Vec<AdjacentEdge>, restrict_to_selection: bool,
                       restrict_to_unvisited: bool) -> Self {
        let edges = edges.into_iter()
            .filter(|e| (!restrict_to_selection || e.selected)
                     && (!restrict_to_unvisited || !e.visited)).collect();
        Self { edges, state: IterState::new(false),
               restrict_to_selection, restrict_to_unvisited }
    }
    pub fn iternext(&mut self) -> Result<&AdjacentEdge, String> {
        let pos = self.state.advance(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn object(&self) -> Result<&AdjacentEdge, String> {
        let pos = self.state.check_object(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn is_incoming(&self) -> Result<bool, String> { Ok(self.object()?.is_incoming) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn filtering_and_iteration() {
        assert_eq!(TYPE_DESCRIPTOR.base, "Iterator");
        let edges = vec![
            AdjacentEdge { viewedge_id: 1, is_incoming: true, selected: true, visited: false },
            AdjacentEdge { viewedge_id: 2, is_incoming: false, selected: false, visited: false }];
        let mut it = AdjacencyIterator::init_vertex(edges, true, true);
        assert_eq!(it.iternext().unwrap().viewedge_id, 1);
        assert!(it.is_incoming().unwrap());
        assert!(it.iternext().is_err());
    }
}
