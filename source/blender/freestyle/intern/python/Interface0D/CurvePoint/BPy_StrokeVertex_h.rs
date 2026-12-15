//! Python binding header for StrokeVertex: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/CurvePoint/BPy_StrokeVertex.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "StrokeVertex";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "CurvePoint";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "StrokeVertex";
/// Subclasses for which the upstream `BPy_StrokeVertex_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &[];
/// `BPy_StrokeVertex_Check(v)`: isinstance test against StrokeVertex or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_StrokeVertex`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_StrokeVertex {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
}
impl Default for BPy_StrokeVertex {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None }
    }
}
impl BPy_StrokeVertex {
    pub fn new(wrapped: impl Into<String>) -> Self {
        Self { wrapped: Some(wrapped.into()), ..Self::default() }
    }
    /// Dealloc upstream drops the wrapped object; modelled by clearing it.
    pub fn dealloc(&mut self) { self.wrapped = None; }
    pub fn is_alive(&self) -> bool { self.wrapped.is_some() }
}

/// `StrokeVertex_mathutils_register_callback()`: registers the mathutils Vector callback for StrokeVertex
/// (sequence-style index access to its point/normal data). Returns the
/// callback name that would be registered; no FFI is performed.
pub fn StrokeVertex_mathutils_register_callback() -> &'static str { "StrokeVertex_mathutils_register_callback" }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn type_identity() {
        assert_eq!(TYPE_NAME, "StrokeVertex");
        assert_eq!(BASE_TYPE, "CurvePoint");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_StrokeVertex::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_StrokeVertex::default().base_type, BASE_TYPE);
    }
}
