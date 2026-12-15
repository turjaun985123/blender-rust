//! Python binding header for FEdgeSmooth: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/FEdge/BPy_FEdgeSmooth.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "FEdgeSmooth";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "FEdge";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "FEdgeSmooth";
/// Subclasses for which the upstream `BPy_FEdgeSmooth_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &[];
/// `BPy_FEdgeSmooth_Check(v)`: isinstance test against FEdgeSmooth or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_FEdgeSmooth`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_FEdgeSmooth {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
}
impl Default for BPy_FEdgeSmooth {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None }
    }
}
impl BPy_FEdgeSmooth {
    pub fn new(wrapped: impl Into<String>) -> Self {
        Self { wrapped: Some(wrapped.into()), ..Self::default() }
    }
    /// Dealloc upstream drops the wrapped object; modelled by clearing it.
    pub fn dealloc(&mut self) { self.wrapped = None; }
    pub fn is_alive(&self) -> bool { self.wrapped.is_some() }
}

/// `FEdgeSmooth_mathutils_register_callback()`: registers the mathutils Vector callback for FEdgeSmooth
/// (sequence-style index access to its point/normal data). Returns the
/// callback name that would be registered; no FFI is performed.
pub fn FEdgeSmooth_mathutils_register_callback() -> &'static str { "FEdgeSmooth_mathutils_register_callback" }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn type_identity() {
        assert_eq!(TYPE_NAME, "FEdgeSmooth");
        assert_eq!(BASE_TYPE, "FEdge");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_FEdgeSmooth::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_FEdgeSmooth::default().base_type, BASE_TYPE);
    }
}
