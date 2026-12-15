//! Rust equivalent of `mathutils_bvhtree.hh`: module init + type identity.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_bvhtree.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyTypeObject(pub &'static str);
pub const PY_BVHTREE_TYPE: PyTypeObject = PyTypeObject("mathutils.bvhtree.BVHTree");

pub fn py_bvhtree_check(py_type: PyTypeObject) -> bool {
    py_type == PY_BVHTREE_TYPE || py_type.0.starts_with("mathutils.bvhtree.BVHTree.")
}
pub fn py_bvhtree_check_exact(py_type: PyTypeObject) -> bool { py_type == PY_BVHTREE_TYPE }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_bvhtree() -> ModuleDef {
    ModuleDef { name: "mathutils.bvhtree", methods: &["BVHTree"] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_identity() {
        assert!(py_bvhtree_check_exact(PY_BVHTREE_TYPE));
        assert_eq!(py_init_mathutils_bvhtree().name, "mathutils.bvhtree");
    }
}
