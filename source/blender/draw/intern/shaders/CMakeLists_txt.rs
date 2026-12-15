//! Rust equivalent of upstream `source/blender/draw/intern/shaders/CMakeLists.txt` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

pub const INC_GLSL: &[&str] = &[
    ".",
    "..",
    "../../../blenlib",
    "../../../gpu",
    "../../../gpu/intern",
    "../../../gpu/shaders",
    "../../../gpu/shaders/common",
    "../../../gpu/shaders/compat",
    "../../engines/gpencil",
];
pub const SRC_BSL: &[&str] = &["bsl_shader_linting.cc"];
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CmakeConfig{
    pub inc_glsl:Vec<String>,
    pub src_bsl:Vec<String>,
    pub with_gpu_shader_cpp_compilation:bool,
    pub cpp_shader_target:Option<String>,
}
pub fn configure(with_gpu_shader_cpp_compilation:bool)->CmakeConfig{
    CmakeConfig{
        inc_glsl:INC_GLSL.iter().map(|s|s.to_string()).collect(),
        src_bsl:SRC_BSL.iter().map(|s|s.to_string()).collect(),
        with_gpu_shader_cpp_compilation,
        cpp_shader_target:if with_gpu_shader_cpp_compilation{
            Some("draw_cpp_shaders_bsl".into())}else{None},
    }
}
pub fn compile_sources_as_cpp(target:&str,sources:&[&str],_flags:&str)->String{
    format!("{}: {}",target,sources.join(" "))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn cpp_compilation_gate(){
        assert!(configure(false).cpp_shader_target.is_none());
        assert_eq!(configure(true).cpp_shader_target.as_deref(),
                   Some("draw_cpp_shaders_bsl"));
        assert_eq!(INC_GLSL.len(),9);
    }
}
