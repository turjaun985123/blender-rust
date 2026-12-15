//! BPy_BinaryPredicate1D.cpp: predicate type + 5 subclasses, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_BinaryPredicate1D.cpp";
pub const ORIGINAL_LINES: u32 = 213;
pub const STATUS: &str = "written-partial: CPython type registration/refcounting";
pub const TYPE_NAME: &str = "BinaryPredicate1D";
pub const CALL_KWLIST: &[&str] = &["inter1", "inter2"];
pub const GETSETTERS: &[&str] = &["name"];
pub const FLAGS: &[&str] = &["Py_TPFLAGS_DEFAULT", "Py_TPFLAGS_BASETYPE"];
/// Subtypes registered by BinaryPredicate1D_Init upstream.
pub const SUBTYPES: &[&str] = &["FalseBP1D", "Length2DBP1D", "SameShapeIdBP1D",
    "TrueBP1D", "ViewMapGradientNormBP1D"];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BinaryPredicate1D { pub type_name: String, pub result: bool,
    pub is_base_exact: bool }
impl BinaryPredicate1D {
    pub fn new(type_name: &str) -> Self { Self { type_name: type_name.into(),
        result: false, is_base_exact: type_name == TYPE_NAME } }
    pub fn repr(&self, addr: usize) -> String {
        format!("type: {} - address: {:#x}", self.type_name, addr) }
    pub fn name(&self) -> &str { &self.type_name }
    pub fn call(&mut self, op_result: i32, result: bool) -> Result<bool, String> {
        if self.is_base_exact {
            return Err("__call__ method not properly overridden".into()); }
        if op_result < 0 {
            return Err(format!("{} __call__ method failed", self.type_name)); }
        self.result = result;
        Ok(self.result) }
    /// Built-in subtype semantics over stand-in operands.
    pub fn builtin_result(type_name: &str, len1: f64, len2: f64,
                          shape1: u64, shape2: u64) -> Option<bool> {
        match type_name {
            "TrueBP1D" => Some(true), "FalseBP1D" => Some(false),
            "Length2DBP1D" => Some(len1 < len2),
            "SameShapeIdBP1D" => Some(shape1 == shape2),
            _ => None } }
}
pub fn binary_predicate_1d_init(module_present: bool, types_ready: &[bool]) -> i32 {
    if !module_present || types_ready.iter().any(|r| !r) { -1 } else { 0 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(SUBTYPES.len(), 5);
        let mut base = BinaryPredicate1D::new(TYPE_NAME);
        assert!(base.call(0, true).is_err());
        let mut sub = BinaryPredicate1D::new("Length2DBP1D");
        assert_eq!(sub.call(0, true), Ok(true));
        assert_eq!(BinaryPredicate1D::builtin_result("Length2DBP1D", 1.0, 2.0, 0, 0), Some(true));
        assert_eq!(BinaryPredicate1D::builtin_result("SameShapeIdBP1D", 0.0, 0.0, 3, 3), Some(true));
        assert_eq!(binary_predicate_1d_init(true, &[true; 6]), 0);
        assert_eq!(binary_predicate_1d_init(true, &[true, false]), -1); } }
