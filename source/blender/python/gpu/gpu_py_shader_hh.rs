//! Declarations for `source/blender/python/gpu/gpu_py_shader.hh`.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_shader.hh";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

/// `USE_GPU_PY_REFERENCES`: string/source PyObjects are kept alive because
/// create-info APIs hold them by reference.
pub const USE_GPU_PY_REFERENCES: bool = true;
pub const SHADER_TYPE_NAME: &str = "GPUShader";
pub const SHADER_TYPE_SYMBOL: &str = "BPyGPUShader_Type";
pub const CREATE_INFO_TYPE_NAME: &str = "GPUShaderCreateInfo";
pub const CREATE_INFO_TYPE_SYMBOL: &str = "BPyGPUShaderCreateInfo_Type";
pub const STAGE_INTERFACE_TYPE_NAME: &str = "GPUStageInterfaceInfo";
pub const STAGE_INTERFACE_TYPE_SYMBOL: &str = "BPyGPUStageInterfaceInfo_Type";
pub const INIT_SYMBOL: &str = "bpygpu_shader_init";
pub const MODULE_NAME: &str = "gpu.shader";

/// `BPyGPUShader { gpu::Shader *shader; bool is_builtin; }`.
#[derive(Debug, Clone, PartialEq)]
pub struct BPyGpuShader { pub shader: Option<u64>, pub is_builtin: bool }
impl BPyGpuShader {
    pub fn check(type_name: &str) -> bool { type_name == SHADER_TYPE_NAME }
}
pub fn create_shader(shader: u64, is_builtin: bool) -> BPyGpuShader {
    BPyGpuShader { shader: Some(shader), is_builtin }
}
/// `BPyGPUStageInterfaceInfo { GPUStageInterfaceInfo *interface; references }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BPyGpuStageInterfaceInfo {
    pub interface: Option<u64>,
    pub references: Vec<String>,
}
impl BPyGpuStageInterfaceInfo {
    pub fn check(type_name: &str) -> bool { type_name == STAGE_INTERFACE_TYPE_NAME }
}
/// `BPyGPUShaderCreateInfo`: info handle, kept-alive sources/references,
/// and the running push-constant size.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BPyGpuShaderCreateInfo {
    pub info: Option<u64>,
    pub vertex_source: Option<String>,
    pub fragment_source: Option<String>,
    pub compute_source: Option<String>,
    pub typedef_source: Option<String>,
    pub references: Vec<String>,
    pub constants_total_size: usize,
}
impl BPyGpuShaderCreateInfo {
    pub fn check(type_name: &str) -> bool { type_name == CREATE_INFO_TYPE_NAME }
}
/// `bpygpu_shader_is_polyline(shader)` is decided by the shader record in
/// the `.cc` unit; the header only declares it.
pub const IS_POLYLINE_SYMBOL: &str = "bpygpu_shader_is_polyline";
#[cfg(test)]
mod tests { use super::*;
    #[test] fn checks() {
        assert!(BPyGpuShader::check("GPUShader"));
        assert!(create_shader(1, true).is_builtin);
        assert!(USE_GPU_PY_REFERENCES);
    } }
