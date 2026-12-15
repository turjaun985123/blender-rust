//! BPy_BinaryPredicate1D.h: Python type descriptor over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_BinaryPredicate1D.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";
pub const TYPE_NAME: &str = "BinaryPredicate1D";
pub const FIELD: &str = "bp1D";
pub const INIT_FN: &str = "BinaryPredicate1D_Init";
pub const CHECK_MACRO: &str = "BPy_BinaryPredicate1D_Check";
/// Wrapper stand-in holding the wrapped object id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPyWrapper { pub wrapped_id: Option<u64> }
impl BPyWrapper {
    pub fn new(id: u64) -> Self { Self { wrapped_id: Some(id) } }
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
    pub fn init(module_present: bool) -> i32 { if module_present { 0 } else { -1 } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert!(BPyWrapper::check(TYPE_NAME));
        assert!(!BPyWrapper::check("Other"));
        assert_eq!(BPyWrapper::init(true), 0); assert_eq!(BPyWrapper::init(false), -1);
        assert_eq!(BPyWrapper::new(3).wrapped_id, Some(3)); } }
