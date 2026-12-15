//! Python binding for Director.cpp: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Director.cpp";
pub const ORIGINAL_LINES: u32 = 346;
pub const STATUS: &str = "written";

/// Dispatch table: Director entry points forwarding C++ calls to Python overrides.
pub const DIRECTOR_CALLS: &[(&str, &str)] = &[
    ("Director_BPy_BinaryPredicate0D___call__", "py_bp0D"),
    ("Director_BPy_BinaryPredicate1D___call__", "py_bp1D"),
    ("Director_BPy_UnaryPredicate0D___call__", "py_up0D"),
    ("Director_BPy_UnaryPredicate1D___call__", "py_up1D"),
    ("Director_BPy_UnaryFunction0D___call__", "py_uf0D"),
    ("Director_BPy_UnaryFunction1D___call__", "py_uf1D"),
    ("Director_BPy_StrokeShader_shade", "py_ss"),
    ("Director_BPy_ChainingIterator_init", "py_c_it"),
    ("Director_BPy_ChainingIterator_traverse", "py_c_it")];
/// A wrapped Python callable stand-in; uninitialized references error as upstream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Director { pub py_ref: Option<String> }
impl Director {
    pub fn new(py_ref: Option<&str>) -> Self { Self { py_ref: py_ref.map(|s| s.to_string()) } }
    fn require(&self, field: &str) -> Result<&str, String> {
        self.py_ref.as_deref().ok_or_else(|| format!("Reference to Python object ({field}) not initialized")) }
    pub fn call_predicate<F: Fn(u64) -> bool>(&self, field: &str, arg: u64, f: F) -> Result<bool, String> {
        self.require(field)?; Ok(f(arg)) }
    pub fn call_function<F: Fn(u64) -> f64>(&self, field: &str, arg: u64, f: F) -> Result<f64, String> {
        self.require(field)?; Ok(f(arg)) }
    pub fn shade<F: Fn(usize) -> usize>(&self, stroke_vertices: usize, f: F) -> Result<usize, String> {
        self.require("py_ss")?; Ok(f(stroke_vertices)) }
    pub fn chaining_init(&self) -> Result<(), String> { self.require("py_c_it")?; Ok(()) }
    /// Traverse returns the next edge id; a wrong-typed return errors upstream.
    pub fn chaining_traverse<F: Fn() -> Option<u64>>(&self, f: F) -> Result<u64, String> {
        self.require("py_c_it")?;
        f().ok_or_else(|| "traverse method returned a wrong value".to_string()) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn director_logic() {
        assert_eq!(DIRECTOR_CALLS.len(), 9);
        let d = Director::new(Some("obj"));
        assert!(d.call_predicate("py_up1D", 3, |x| x > 2).unwrap());
        assert_eq!(d.chaining_traverse(|| Some(7)).unwrap(), 7);
        let empty = Director::default();
        assert_eq!(empty.shade(1, |n| n).unwrap_err(),
                   "Reference to Python object (py_ss) not initialized");
        assert!(d.chaining_traverse(|| None).is_err());
    }
}
