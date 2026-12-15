//! Python binding header for ChainPredicateIterator: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_ChainPredicateIterator.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "ChainPredicateIterator";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "ChainingIterator";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "ChainPredicateIterator";
/// Subclasses for which the upstream `BPy_ChainPredicateIterator_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &[];
/// `BPy_ChainPredicateIterator_Check(v)`: isinstance test against ChainPredicateIterator or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_ChainPredicateIterator`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_ChainPredicateIterator {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
    pub upred: Option<String>,
    pub bpred: Option<String>,
}
impl Default for BPy_ChainPredicateIterator {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None, upred: None, bpred: None }
    }
}
impl BPy_ChainPredicateIterator {
    pub fn new(wrapped: impl Into<String>) -> Self {
        Self { wrapped: Some(wrapped.into()), ..Self::default() }
    }
    /// Dealloc upstream drops the wrapped object; modelled by clearing it.
    pub fn dealloc(&mut self) { self.wrapped = None; }
    pub fn is_alive(&self) -> bool { self.wrapped.is_some() }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn type_identity() {
        assert_eq!(TYPE_NAME, "ChainPredicateIterator");
        assert_eq!(BASE_TYPE, "ChainingIterator");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_ChainPredicateIterator::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_ChainPredicateIterator::default().base_type, BASE_TYPE);
    }
}
