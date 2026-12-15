//! BPy_BinaryPredicate0D.cpp: predicate type descriptor + call logic, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_BinaryPredicate0D.cpp";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: CPython type registration/refcounting";
pub const TYPE_NAME: &str = "BinaryPredicate0D";
pub const CALL_KWLIST: &[&str] = &["inter1", "inter2"];
pub const GETSETTERS: &[&str] = &["name"];
pub const FLAGS: &[&str] = &["Py_TPFLAGS_DEFAULT", "Py_TPFLAGS_BASETYPE"];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BinaryPredicate0D { pub type_name: String, pub result: bool,
    pub is_base_exact: bool }
impl BinaryPredicate0D {
    pub fn new(type_name: &str) -> Self { Self { type_name: type_name.into(),
        result: false, is_base_exact: type_name == TYPE_NAME } }
    pub fn repr(&self, addr: usize) -> String {
        format!("type: {} - address: {:#x}", self.type_name, addr) }
    pub fn name(&self) -> &str { &self.type_name }
    /// __call__: base exact type errors; negative operator() is failure.
    pub fn call(&mut self, op_result: i32, result: bool) -> Result<bool, String> {
        if self.is_base_exact {
            return Err("__call__ method not properly overridden".into()); }
        if op_result < 0 {
            return Err(format!("{} __call__ method failed", self.type_name)); }
        self.result = result;
        Ok(self.result) }
}
pub fn binary_predicate_0d_init(module_present: bool, type_ready: bool) -> i32 {
    if !module_present || !type_ready { -1 } else { 0 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut base = BinaryPredicate0D::new(TYPE_NAME);
        assert!(base.call(0, true).is_err());
        let mut sub = BinaryPredicate0D::new("TrueBP0D");
        assert_eq!(sub.call(0, true), Ok(true));
        assert!(sub.call(-1, false).unwrap_err().contains("TrueBP0D"));
        assert_eq!(sub.name(), "TrueBP0D");
        assert_eq!(binary_predicate_0d_init(true, false), -1); } }
