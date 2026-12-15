//! Python binding header for orientedViewEdgeIterator: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_orientedViewEdgeIterator.h";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "orientedViewEdgeIterator";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "Iterator";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "ViewVertexInternal::orientedViewEdgeIterator";
/// Subclasses for which the upstream `BPy_orientedViewEdgeIterator_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &[];
/// `BPy_orientedViewEdgeIterator_Check(v)`: isinstance test against orientedViewEdgeIterator or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_orientedViewEdgeIterator`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_orientedViewEdgeIterator {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
    pub reversed: bool,
    pub at_start: bool,
}
impl Default for BPy_orientedViewEdgeIterator {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None, reversed: false, at_start: false }
    }
}
impl BPy_orientedViewEdgeIterator {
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
        assert_eq!(TYPE_NAME, "orientedViewEdgeIterator");
        assert_eq!(BASE_TYPE, "Iterator");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_orientedViewEdgeIterator::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_orientedViewEdgeIterator::default().base_type, BASE_TYPE);
    }
}
