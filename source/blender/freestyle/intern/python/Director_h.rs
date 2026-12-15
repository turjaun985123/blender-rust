//! Header declarations for Director.h as descriptor tables over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Director.h";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";

/// Director entry points declared here, with the Python-reference field each needs.
pub const DIRECTOR_DECLARATIONS: &[(&str, &str)] = &[
    ("Director_BPy_BinaryPredicate0D___call__", "py_bp0D"),
    ("Director_BPy_BinaryPredicate1D___call__", "py_bp1D"),
    ("Director_BPy_UnaryFunction0D___call__", "py_uf0D"),
    ("Director_BPy_UnaryFunction1D___call__", "py_uf1D"),
    ("Director_BPy_UnaryPredicate0D___call__", "py_up0D"),
    ("Director_BPy_UnaryPredicate1D___call__", "py_up1D"),
    ("Director_BPy_StrokeShader_shade", "py_ss"),
    ("Director_BPy_ChainingIterator_init", "py_c_it"),
    ("Director_BPy_ChainingIterator_traverse", "py_c_it")];
/// Forward-declared wrapped types the Director signatures reference.
pub const FORWARD_TYPES: &[&str] = &["UnaryPredicate0D", "UnaryPredicate1D", "BinaryPredicate0D",
    "BinaryPredicate1D", "ChainingIterator", "AdjacencyIterator", "Interface0D", "Interface1D",
    "Interface0DIterator", "Stroke", "StrokeShader"];
pub fn required_field(entry: &str) -> Option<&'static str> {
    DIRECTOR_DECLARATIONS.iter().find(|(n, _)| *n == entry).map(|(_, f)| *f) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn director_header_logic() {
        assert_eq!(DIRECTOR_DECLARATIONS.len(), 9);
        assert_eq!(required_field("Director_BPy_StrokeShader_shade"), Some("py_ss"));
        assert_eq!(required_field("nope"), None);
    }
}
