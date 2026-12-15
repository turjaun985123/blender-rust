//! Python binding for Iterator: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Iterator.cpp";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method { pub name: &'static str, pub flags: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub hierarchy: &'static str,
    pub basetype: bool, pub methods: &'static [Method], pub getsets: &'static [GetSet],
    pub type_constants: &'static [(&'static str, i64)], pub registered_types: &'static [&'static str] }
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "Iterator", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "increment", flags: "METH_NOARGS" }, Method { name: "decrement", flags: "METH_NOARGS" }], getsets: &[GetSet { name: "name", writable: false }, GetSet { name: "is_begin", writable: false }, GetSet { name: "is_end", writable: false }],
    type_constants: &[], registered_types: &["Iterator", "AdjacencyIterator", "Interface0DIterator", "CurvePointIterator", "StrokeVertexIterator", "SVertexIterator", "ViewEdgeIterator", "ChainingIterator"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in iterator position over `len` elements; begin/end flags and bounded steps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Iterator { pub name: String, pub index: usize, pub len: usize }
impl Iterator {
    pub fn new(name: &str, len: usize) -> Self { Self { name: name.to_string(), index: 0, len } }
    pub fn is_begin(&self) -> bool { self.index == 0 }
    pub fn is_end(&self) -> bool { self.index >= self.len }
    pub fn increment(&mut self) -> Result<(), String> {
        if self.is_end() { return Err("cannot increment any more".to_string()); }
        self.index += 1; Ok(()) }
    pub fn decrement(&mut self) -> Result<(), String> {
        if self.is_begin() { return Err("cannot decrement any more".to_string()); }
        self.index -= 1; Ok(()) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn iterator_logic() {
        assert_eq!(TYPE_DESCRIPTOR.registered_types.len(), 8);
        let mut it = Iterator::new("Iterator", 2);
        assert!(it.is_begin()); assert!(it.decrement().is_err());
        it.increment().unwrap(); it.increment().unwrap();
        assert!(it.is_end()); assert!(it.increment().is_err());
        it.decrement().unwrap(); assert_eq!(it.index, 1);
    }
}
