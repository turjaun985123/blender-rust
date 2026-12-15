//! Rust port of upstream Blender file `source/blender/shader_fx/CMakeLists.txt` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: CMake execution recorded as build plan";


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    pub target: &'static str,
    pub include_dirs: Vec<&'static str>,
    pub system_include_dirs: Vec<&'static str>,
    pub src: Vec<&'static str>,
    pub link_libs: Vec<&'static str>,
    pub dependencies: Vec<&'static str>,
}
pub fn build_plan() -> BuildPlan {
    BuildPlan {
        target: "bf_shader_fx",
        include_dirs: vec![".", "intern", "../editors/include", "../makesrna",
                           "../../../intern/eigen", "${CMAKE_BINARY_DIR}/source/blender/makesrna"],
        system_include_dirs: vec![],
        src: vec!["intern/FX_shader_util.hh", "intern/FX_ui_common.cc",
                  "intern/FX_shader_blur.cc", "intern/FX_shader_colorize.cc",
                  "intern/FX_shader_flip.cc", "intern/FX_shader_glow.cc",
                  "intern/FX_shader_pixel.cc", "intern/FX_shader_rim.cc",
                  "intern/FX_shader_shadow.cc", "intern/FX_shader_swirl.cc",
                  "intern/FX_shader_util.cc", "intern/FX_shader_wave.cc",
                  "intern/FX_ui_common.hh", "FX_shader_types.hh"],
        link_libs: vec!["bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blentranslation",
                        "bf::bmesh", "bf::depsgraph", "bf::dna", "bf::intern::guardedalloc",
                        "bf::render", "bf::windowmanager", "bf::dependencies::zlib"]
                        .into_iter().map(|s| s).collect(),
        dependencies: vec!["bf_rna"], // RNA_prototypes.hh
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() {
        let p = build_plan();
        assert_eq!(p.src.len(), 14);
        assert_eq!(p.dependencies, vec!["bf_rna"]);
    }
}
