//! Rust equivalent of `mathutils_kdtree.hh`: module init + type identity.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_kdtree.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyTypeObject(pub &'static str);
pub const PY_KDTREE_TYPE: PyTypeObject = PyTypeObject("mathutils.kdtree.KDTree");

pub fn py_kdtree_check(py_type: PyTypeObject) -> bool {
    py_type == PY_KDTREE_TYPE || py_type.0.starts_with("mathutils.kdtree.KDTree.")
}
pub fn py_kdtree_check_exact(py_type: PyTypeObject) -> bool { py_type == PY_KDTREE_TYPE }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_kdtree() -> ModuleDef {
    ModuleDef { name: "mathutils.kdtree", methods: &["KDTree"] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_identity() {
        assert!(py_kdtree_check_exact(PY_KDTREE_TYPE));
    }
}
