//! BPy_BBox.cpp: BBox Python type descriptor + stand-in logic, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_BBox.cpp";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: CPython type registration/refcounting";
pub const TYPE_NAME: &str = "BBox";
pub const FLAGS: &[&str] = &["Py_TPFLAGS_DEFAULT", "Py_TPFLAGS_BASETYPE"];
pub const SLOTS: &[(&str, &str)] = &[("tp_dealloc","BBox_dealloc"),("tp_repr","BBox_repr"),
    ("tp_doc","BBox_doc"),("tp_init","BBox_init"),("tp_new","PyType_GenericNew")];
pub const DOC: &str = "Class for representing a bounding box.";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPyBBox { pub min: [f64; 3], pub max: [f64; 3], pub empty: bool }
impl Default for BPyBBox {
    fn default() -> Self { Self { min: [0.0; 3], max: [0.0; 3], empty: true } } }
impl BPyBBox {
    /// __init__ takes no arguments upstream.
    pub fn init(arg_count: usize) -> Result<Self, String> {
        if arg_count != 0 { return Err("BBox.__init__ takes no arguments".into()); }
        Ok(Self::default()) }
    pub fn repr(&self, addr: usize) -> String { format!("BBox - address: {addr:#x}") }
    pub fn extend(&mut self, p: [f64; 3]) {
        if self.empty { self.min = p; self.max = p; self.empty = false; return; }
        for i in 0..3 { self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]); } }
}
pub fn bbox_init(module_present: bool, type_ready: bool) -> i32 {
    if !module_present || !type_ready { -1 } else { 0 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(SLOTS.len(), 5);
        assert!(BPyBBox::init(0).is_ok()); assert!(BPyBBox::init(1).is_err());
        let mut b = BPyBBox::default(); b.extend([1.0, 2.0, 3.0]); b.extend([0.0, 5.0, 1.0]);
        assert_eq!(b.min, [0.0, 2.0, 1.0]); assert_eq!(b.max, [1.0, 5.0, 3.0]);
        assert_eq!(bbox_init(true, true), 0); assert_eq!(bbox_init(false, true), -1); } }
