//! `gpu.types` module registration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_types.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing) (PyType_Ready/PyModule_AddType registration)";

pub const MODULE_NAME: &str = "gpu.types";
/// Types readied and added to the module, in upstream order:
/// (type symbol, Python type name).
pub const TYPES: &[(&str, &str)] = &[
    ("BPyGPU_BufferType", "Buffer"),
    ("BPyGPUVertFormat_Type", "GPUVertFormat"),
    ("BPyGPUVertBuf_Type", "GPUVertBuf"),
    ("BPyGPUIndexBuf_Type", "GPUIndexBuf"),
    ("BPyGPUBatch_Type", "GPUBatch"),
    ("BPyGPUOffScreen_Type", "GPUOffScreen"),
    ("BPyGPUShader_Type", "GPUShader"),
    ("BPyGPUTexture_Type", "GPUTexture"),
    ("BPyGPUFrameBuffer_Type", "GPUFrameBuffer"),
    ("BPyGPUUniformBuf_Type", "GPUUniformBuf"),
    ("BPyGPUStorageBuf_Type", "GPUStorageBuf"),
    ("BPyGPUShaderCreateInfo_Type", "GPUShaderCreateInfo"),
    ("BPyGPUStageInterfaceInfo_Type", "GPUStageInterfaceInfo"),
    ("PyGPUMatrixStackContext_Type", "MatrixStackContext"),
    ("PyGPUOffscreenStackContext_Type", "OffScreenStackContext"),
    ("BPyGPU_DeviceType", "gpu.platform.GPUDevice"),
];
/// `bpygpu_types_init()`: ready every type first; any failure aborts
/// before the module is created. Then add each type to `gpu.types`.
#[derive(Debug, Clone, PartialEq)]
pub struct TypesModule { pub name: &'static str, pub types: Vec<&'static str> }
pub fn bpygpu_types_init(ready_failures: &[&str]) -> Result<TypesModule, String> {
    for (symbol, _) in TYPES {
        if ready_failures.contains(symbol) {
            return Err(format!("PyType_Ready failed for {symbol}"));
        }
    }
    Ok(TypesModule {
        name: MODULE_NAME,
        types: TYPES.iter().map(|(_, name)| *name).collect(),
    })
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn init_order_and_failure() {
        let m = bpygpu_types_init(&[]).unwrap();
        assert_eq!(m.types.len(), 16);
        assert_eq!(m.types[0], "Buffer");
        assert!(bpygpu_types_init(&["BPyGPUTexture_Type"]).is_err());
    }
}
