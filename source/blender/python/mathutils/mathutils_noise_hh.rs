//! Rust equivalent of `mathutils_noise.hh`: module init declaration.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_noise.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_noise() -> ModuleDef {
    ModuleDef {
        name: "mathutils.noise",
        methods: &[
            "seed_set", "random", "random_unit_vector", "random_vector", "noise",
            "noise_vector", "turbulence", "turbulence_vector", "fractal",
            "multi_fractal", "variable_lacunarity", "hetero_terrain",
            "hybrid_multi_fractal", "ridged_multi_fractal", "voronoi", "cell",
            "cell_vector",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_surface() {
        assert_eq!(py_init_mathutils_noise().methods.len(), 17);
    }
}
