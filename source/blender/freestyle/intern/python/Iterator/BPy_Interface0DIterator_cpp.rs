//! Python binding for Interface0DIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_Interface0DIterator.cpp";
pub const ORIGINAL_LINES: u32 = 261;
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
    name: "Interface0DIterator", base: "Iterator", doc: "Iterator > Interface0DIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(it)", "__init__(inter)", "__init__(brother)"],
    methods: &["__init__"], getsets: &[GetSet { name: "object", writable: false }, GetSet { name: "t", writable: false }, GetSet { name: "u", writable: false }, GetSet { name: "at_last", writable: false }], registered_types: &["Interface0DIterator"] };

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
pub struct Interface0D { pub point: [f64; 3], pub t: f32, pub u: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Interface0DIterator { pub items: Vec<Interface0D>, pub state: IterState }
impl Interface0DIterator {
    /// `__init__(inter)`: iterate the samples of an Interface1D.
    pub fn init_interface1d(samples: Vec<Interface0D>) -> Self {
        Self { items: samples, state: IterState::new(false) }
    }
    /// `__init__(it)`: nested iterator copy (convert_nested_it upstream
    /// accepts Interface0D/StrokeVertex/SVertex/CurvePoint iterators).
    pub fn init_nested(other: &Self) -> Self { other.clone() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn convert_nested_it(type_name: &str) -> Result<(), String> {
        match type_name {
            "Interface0DIterator" | "StrokeVertexIterator" | "SVertexIterator"
            | "CurvePointIterator" => Ok(()),
            _ => Err("invalid argument(s)".to_string()),
        }
    }
    pub fn iternext(&mut self) -> Result<&Interface0D, String> {
        let pos = self.state.advance(self.items.len())?;
        Ok(&self.items[pos])
    }
    pub fn object(&self) -> Result<&Interface0D, String> {
        let pos = self.state.check_object(self.items.len())?;
        Ok(&self.items[pos])
    }
    pub fn t(&self) -> Result<f32, String> { Ok(self.object()?.t) }
    pub fn u(&self) -> Result<f32, String> { Ok(self.object()?.u) }
    pub fn at_last(&self) -> bool { self.state.at_last(self.items.len()) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn nested_and_iteration() {
        assert!(Interface0DIterator::convert_nested_it("StrokeVertexIterator").is_ok());
        assert!(Interface0DIterator::convert_nested_it("int").is_err());
        let mut it = Interface0DIterator::init_interface1d(vec![
            Interface0D { t: 0.0, ..Default::default() },
            Interface0D { t: 1.0, ..Default::default() }]);
        assert!(!it.at_last());
        assert_eq!(it.iternext().unwrap().t, 0.0);
        assert_eq!(it.iternext().unwrap().t, 1.0);
        assert!(it.at_last());
        assert!(it.iternext().is_err());
    }
}
