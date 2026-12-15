//! Rust equivalent of `mathutils_interpolate.hh`: module init declaration.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_interpolate.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub doc: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_interpolate() -> ModuleDef {
    ModuleDef {
        name: "mathutils.interpolate",
        doc: "The Blender interpolate module.",
        methods: &["poly_3d_calc"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_surface() {
        assert_eq!(py_init_mathutils_interpolate().methods, &["poly_3d_calc"]);
    }
}
