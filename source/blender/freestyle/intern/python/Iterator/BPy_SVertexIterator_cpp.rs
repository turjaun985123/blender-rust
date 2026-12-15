//! Python binding for SVertexIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_SVertexIterator.cpp";
pub const ORIGINAL_LINES: u32 = 207;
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
    name: "SVertexIterator", base: "Iterator", doc: "Iterator > SVertexIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(vertex, begin, previous_edge, next_edge, t)"],
    methods: &["__init__"], getsets: &[GetSet { name: "object", writable: false }, GetSet { name: "t", writable: false }, GetSet { name: "u", writable: false }], registered_types: &["SVertexIterator"] };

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
pub struct SVertex { pub point: [f64; 3], pub t: f32, pub u: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SVertexIterator { pub items: Vec<SVertex>, pub state: IterState,
    pub previous_edge_id: Option<u64>, pub next_edge_id: Option<u64>, pub t: f32 }
impl SVertexIterator {
    pub fn init() -> Self { Self { state: IterState::new(false), ..Self::default() } }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    /// Full constructor: interpolate between vertex and begin at t,
    /// remembering the bounding FEdges.
    pub fn init_full(vertex: SVertex, begin: SVertex, previous_edge_id: u64,
                     next_edge_id: u64, t: f32) -> Self {
        let mut mid = vertex.clone();
        for i in 0..3 {
            mid.point[i] = begin.point[i] + (vertex.point[i] - begin.point[i]) * t as f64;
        }
        mid.t = t; mid.u = t;
        Self { items: vec![begin, mid, vertex], state: IterState::new(false),
               previous_edge_id: Some(previous_edge_id),
               next_edge_id: Some(next_edge_id), t }
    }
    pub fn object(&self) -> Result<&SVertex, String> {
        let pos = self.state.check_object(self.items.len())?;
        Ok(&self.items[pos])
    }
    pub fn t(&self) -> Result<f32, String> { Ok(self.object()?.t) }
    pub fn u(&self) -> Result<f32, String> { Ok(self.object()?.u) }
    pub fn iternext(&mut self) -> Result<&SVertex, String> {
        let pos = self.state.advance(self.items.len())?;
        Ok(&self.items[pos])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn full_constructor() {
        assert_eq!(TYPE_DESCRIPTOR.base, "Iterator");
        let mut it = SVertexIterator::init_full(
            SVertex { point: [10.0, 0.0, 0.0], ..Default::default() },
            SVertex::default(), 1, 2, 0.5);
        assert_eq!(it.items[1].point[0], 5.0);
        assert_eq!(it.iternext().unwrap().point[0], 0.0);
    }
}
