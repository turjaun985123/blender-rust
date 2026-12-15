//! Python binding header for UnaryFunction0DFloat: wrapper layout, type check and prototypes.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/BPy_UnaryFunction0DFloat.h";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// Python type name (`tp_name` of the corresponding .cpp type object).
pub const TYPE_NAME: &str = "UnaryFunction0DFloat";
/// Base Python type embedded as the first struct member upstream.
pub const BASE_TYPE: &str = "UnaryFunction0D";
/// Wrapped Freestyle C++ type held by pointer upstream ("" when the
/// wrapper only embeds its base, as for the stroke shaders).
pub const WRAPPED_TYPE: &str = "";
/// Subclasses for which the upstream `BPy_UnaryFunction0DFloat_Check` isinstance test
/// also succeeds.
pub const SUBCLASSES: &[&str] = &["GetCurvilinearAbscissaF0D", "GetParameterF0D", "GetViewMapGradientNormF0D", "ReadCompleteViewMapPixelF0D", "ReadMapPixelF0D", "ReadSteerableViewMapPixelF0D"];
/// `BPy_UnaryFunction0DFloat_Check(v)`: isinstance test against UnaryFunction0DFloat or a subclass.
pub fn check(type_name: &str) -> bool {
    type_name == TYPE_NAME || SUBCLASSES.contains(&type_name)
}
/// Stand-in for `struct BPy_UnaryFunction0DFloat`: embedded base plus the wrapped
/// object (identified by name here; no CPython or C++ pointer is held).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_UnaryFunction0DFloat {
    pub base_type: &'static str,
    pub wrapped: Option<String>,
}
impl Default for BPy_UnaryFunction0DFloat {
    fn default() -> Self {
        Self { base_type: BASE_TYPE, wrapped: None }
    }
}
impl BPy_UnaryFunction0DFloat {
    pub fn new(wrapped: impl Into<String>) -> Self {
        Self { wrapped: Some(wrapped.into()), ..Self::default() }
    }
    /// Dealloc upstream drops the wrapped object; modelled by clearing it.
    pub fn dealloc(&mut self) { self.wrapped = None; }
    pub fn is_alive(&self) -> bool { self.wrapped.is_some() }
}

/// `UnaryFunction0DFloat_Init(module)`: type-ready + module registration, in upstream order.
/// A missing module or a failed type-ready step returns -1 and stops.
pub fn UnaryFunction0DFloat_Init<F>(module_present: bool, mut type_ready: F) -> Result<Vec<&'static str>, i32>
where F: FnMut(&str) -> bool {
    if !module_present { return Err(-1); }
    let mut registered = Vec::new();
    for type_name in std::iter::once(TYPE_NAME).chain(SUBCLASSES.iter().copied()) {
        if !type_ready(type_name) { return Err(-1); }
        registered.push(type_name);
    }
    Ok(registered)
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn type_identity() {
        assert_eq!(TYPE_NAME, "UnaryFunction0DFloat");
        assert_eq!(BASE_TYPE, "UnaryFunction0D");
        assert!(check(TYPE_NAME));
        assert!(!check("NoSuchType"));
        for sub in SUBCLASSES { assert!(check(sub)); }
    }
    #[test] fn wrapper_lifecycle() {
        let mut w = BPy_UnaryFunction0DFloat::new("wrapped");
        assert!(w.is_alive());
        w.dealloc();
        assert!(!w.is_alive());
        assert_eq!(BPy_UnaryFunction0DFloat::default().base_type, BASE_TYPE);
    }
}
