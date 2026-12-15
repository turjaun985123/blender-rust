//! Python binding header for SVertex: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/BPy_SVertex.h";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "SVertex";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "Interface0D";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "SVertex";
/// Subclasses for which the upstream `BPy_SVertex_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &[];
/// `BPy_SVertex_Check(v)`: isinstance test against SVertex or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_SVertex`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_SVertex {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
}
impl Default for BPy_SVertex {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None }
    }
}
impl BPy_SVertex {
    pub fn new(wrapped: impl Into<String>) -> Self {
        Self { wrapped: Some(wrapped.into()), ..Self::default() }
    }
    /// Dealloc upstream drops the wrapped object; modelled by clearing it.
    pub fn dealloc(&mut self) { self.wrapped = None; }
    pub fn is_alive(&self) -> bool { self.wrapped.is_some() }
}

/// `SVertex_mathutils_register_callback()`: registers the mathutils Vector callback for SVertex
/// (sequence-style index access to its point/normal data). Returns the
/// callback name that would be registered; no FFI is performed.
pub fn SVertex_mathutils_register_callback() -> &'static str { "SVertex_mathutils_register_callback" }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn type_identity() {
        assert_eq!(TYPE_NAME, "SVertex");
        assert_eq!(BASE_TYPE, "Interface0D");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_SVertex::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_SVertex::default().base_type, BASE_TYPE);
    }
}
