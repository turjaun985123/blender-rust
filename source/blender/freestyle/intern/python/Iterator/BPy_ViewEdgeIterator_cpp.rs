//! Python binding for ViewEdgeIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_ViewEdgeIterator.cpp";
pub const ORIGINAL_LINES: u32 = 307;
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
    name: "ViewEdgeIterator", base: "Iterator", doc: "Iterator > ViewEdgeIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(brother)", "__init__()", "__init__(begin=None, orientation=True)"],
    methods: &["change_orientation", "__init__"], getsets: &[GetSet { name: "object", writable: false }, GetSet { name: "current_edge", writable: true }, GetSet { name: "orientation", writable: true }, GetSet { name: "begin", writable: true }], registered_types: &["ViewEdgeIterator"] };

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
pub struct ViewEdge { pub id: u64, pub orientation: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewEdgeIterator { pub edges: Vec<ViewEdge>, pub state: IterState,
    pub orientation: bool, pub begin: Option<u64> }
impl ViewEdgeIterator {
    pub fn init() -> Self { Self { orientation: true,
        state: IterState::new(false), ..Self::default() } }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_begin(begin: Option<u64>, orientation: bool) -> Self {
        Self { begin, orientation, state: IterState::new(!orientation),
               ..Self::default() }
    }
    pub fn change_orientation(&mut self) {
        self.orientation = !self.orientation;
        self.state.reversed = !self.orientation;
    }
    pub fn object(&self) -> Result<&ViewEdge, String> {
        let pos = self.state.check_object(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn current_edge(&self) -> Result<&ViewEdge, String> { self.object() }
    pub fn set_current_edge(&mut self, t: &str, edge: ViewEdge) -> Result<(), String> {
        if t != "ViewEdge" { return Err("value must be a ViewEdge".to_string()); }
        let pos = self.state.check_object(self.edges.len())?;
        self.edges[pos] = edge; Ok(())
    }
    pub fn set_orientation(&mut self, t: &str, v: bool) -> Result<(), String> {
        if t != "bool" { return Err("value must be a boolean".to_string()); }
        self.orientation = v;
        self.state.reversed = !v; Ok(())
    }
    pub fn set_begin(&mut self, t: &str, v: Option<u64>) -> Result<(), String> {
        self.begin = check_begin(t, v)?; Ok(())
    }
    pub fn iternext(&mut self) -> Result<&ViewEdge, String> {
        let pos = self.state.advance(self.edges.len())?;
        Ok(&self.edges[pos])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn orientation_flip() {
        let mut it = ViewEdgeIterator::init_begin(None, true);
        it.edges = vec![ViewEdge { id: 1, orientation: true },
                        ViewEdge { id: 2, orientation: true }];
        assert_eq!(it.iternext().unwrap().id, 1);
        it.change_orientation();
        assert!(!it.orientation);
        assert!(it.set_orientation("int", true).is_err());
        assert!(it.set_begin("int", None).is_err());
    }
}
