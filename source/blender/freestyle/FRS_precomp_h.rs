//! FRS_precomp.h: precompiled-header include list as data (see D2606).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/FRS_precomp.h";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";
/// Python C-API header, included first upstream.
pub const PYTHON_HEADER: &str = "Python.h";
/// Standard-library headers precompiled for the freestyle target.
pub const STD_HEADERS: &[&str] = &[
    "algorithm", "deque", "fstream", "iomanip", "iostream", "iterator",
    "list", "map", "math.h", "memory", "set", "sstream", "stack",
    "stdarg.h", "stdbool.h", "string", "time.h", "vector",
];
/// Freestyle Python-binding headers precompiled for the target.
pub const BPY_HEADERS: &[&str] = &[
    "intern/python/BPy_BBox.h", "intern/python/BPy_BinaryPredicate0D.h",
    "intern/python/BPy_BinaryPredicate1D.h", "intern/python/BPy_ContextFunctions.h",
    "intern/python/BPy_Convert.h", "intern/python/BPy_Freestyle.h",
    "intern/python/BPy_FrsMaterial.h", "intern/python/BPy_FrsNoise.h",
    "intern/python/BPy_Id.h", "intern/python/BPy_IntegrationType.h",
    "intern/python/BPy_Interface0D.h", "intern/python/BPy_Interface1D.h",
    "intern/python/BPy_Iterator.h", "intern/python/BPy_MediumType.h",
    "intern/python/BPy_Nature.h", "intern/python/BPy_Operators.h",
    "intern/python/BPy_SShape.h", "intern/python/BPy_StrokeAttribute.h",
    "intern/python/BPy_StrokeShader.h", "intern/python/BPy_UnaryFunction0D.h",
    "intern/python/BPy_UnaryFunction1D.h", "intern/python/BPy_UnaryPredicate0D.h",
    "intern/python/BPy_UnaryPredicate1D.h", "intern/python/BPy_ViewMap.h",
    "intern/python/BPy_ViewShape.h", "intern/python/Director.h",
];
/// All precompiled headers in upstream include order.
pub fn all_headers() -> Vec<&'static str> {
    let mut v = vec![PYTHON_HEADER];
    v.extend_from_slice(STD_HEADERS);
    v.extend_from_slice(BPY_HEADERS);
    v
}
pub fn header_count() -> usize { 1 + STD_HEADERS.len() + BPY_HEADERS.len() }
pub fn is_precompiled(header: &str) -> bool { all_headers().contains(&header) }
/// Render the include block the header expands to.
pub fn include_block() -> String {
    all_headers().iter().map(|h| format!("#include <{h}>\n")).collect()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lists() {
        assert_eq!(STD_HEADERS.len(), 18);
        assert_eq!(BPY_HEADERS.len(), 26);
        assert_eq!(header_count(), 45);
        assert_eq!(all_headers()[0], "Python.h");
        assert!(is_precompiled("intern/python/Director.h"));
        assert!(!is_precompiled("vector.h"));
        assert!(include_block().starts_with("#include <Python.h>\n")); } }
