//! Python binding for StrokeVertexIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_StrokeVertexIterator.cpp";
pub const ORIGINAL_LINES: u32 = 379;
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
    name: "StrokeVertexIterator", base: "Iterator", doc: "Iterator > StrokeVertexIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(brother)", "__init__()", "__init__(stroke)"],
    methods: &["incremented", "decremented", "reversed", "__init__"], getsets: &[GetSet { name: "object", writable: false }, GetSet { name: "t", writable: false }, GetSet { name: "u", writable: false }, GetSet { name: "at_last", writable: false }], registered_types: &["StrokeVertexIterator"] };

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
pub struct StrokeVertex { pub point: [f64; 3], pub t: f32, pub u: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeVertexIterator { pub items: Vec<StrokeVertex>, pub state: IterState }
impl StrokeVertexIterator {
    pub fn init() -> Self { Self { state: IterState::new(false), ..Self::default() } }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init_stroke(vertices: Vec<StrokeVertex>) -> Self {
        Self { items: vertices, state: IterState::new(false) }
    }
    /// Argument must be a StrokeVertexIterator or a Stroke upstream.
    pub fn check_argument(type_name: &str) -> Result<(), String> {
        match type_name {
            "StrokeVertexIterator" | "Stroke" => Ok(()),
            _ => Err("argument 1 must be StrokeVertexIterator or Stroke".to_string()),
        }
    }
    pub fn iternext(&mut self) -> Result<&StrokeVertex, String> {
        let pos = self.state.advance(self.items.len())?;
        Ok(&self.items[pos])
    }
    pub fn incremented(&mut self) -> Result<&StrokeVertex, String> {
        if self.state.index + 1 >= self.items.len() {
            return Err("cannot increment any more".to_string());
        }
        self.state.index += 1;
        self.state.at_start = false;
        self.object()
    }
    pub fn decremented(&mut self) -> Result<&StrokeVertex, String> {
        if self.state.index == 0 {
            return Err("cannot decrement any more".to_string());
        }
        self.state.index -= 1;
        self.object()
    }
    pub fn reversed(&self) -> Self {
        let mut out = self.clone();
        out.state.reversed = !out.state.reversed;
        out.state.at_start = true;
        out.state.index = 0;
        out
    }
    pub fn object(&self) -> Result<&StrokeVertex, String> {
        let pos = self.state.check_object(self.items.len())?;
        Ok(&self.items[pos])
    }
    pub fn t(&self) -> Result<f32, String> { Ok(self.object()?.t) }
    pub fn u(&self) -> Result<f32, String> { Ok(self.object()?.u) }
    pub fn at_last(&self) -> bool { self.state.at_last(self.items.len()) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn increment_decrement_reverse() {
        assert!(StrokeVertexIterator::check_argument("int").is_err());
        let verts = (0..3).map(|i| StrokeVertex { t: i as f32, ..Default::default() }).collect();
        let mut it = StrokeVertexIterator::init_stroke(verts);
        assert!(it.decremented().is_err());
        assert_eq!(it.incremented().unwrap().t, 1.0);
        assert_eq!(it.decremented().unwrap().t, 0.0);
        let mut rev = it.reversed();
        assert_eq!(rev.iternext().unwrap().t, 2.0);
        assert!(rev.at_last() == false);
    }
}
