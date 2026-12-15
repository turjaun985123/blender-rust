//! Python binding header for FEdge: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/BPy_FEdge.h";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "FEdge";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "Interface1D";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "FEdge";
/// Subclasses for which the upstream `BPy_FEdge_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &["FEdgeSharp", "FEdgeSmooth"];
/// `BPy_FEdge_Check(v)`: isinstance test against FEdge or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_FEdge`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_FEdge {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
}
impl Default for BPy_FEdge {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None }
    }
}
impl BPy_FEdge {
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
        assert_eq!(TYPE_NAME, "FEdge");
        assert_eq!(BASE_TYPE, "Interface1D");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_FEdge::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_FEdge::default().base_type, BASE_TYPE);
    }
}
