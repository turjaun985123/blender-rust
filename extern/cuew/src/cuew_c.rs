//! Rust port of `extern/cuew/src/cuew.c` (Blender upstream 7d892b4e).
//! License: Apache-2.0 (Blender Foundation cuew). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/cuew/src/cuew.c";
pub const ORIGINAL_LINES: u32 = 926;
pub const STATUS: &str = "written-partial: dlopen/LoadLibrary dynamic loading and popen(nvcc) execution; loader state, symbol tables, paths and version parsing implemented";

use std::collections::HashSet;
use std::path::{Path, PathBuf};
pub const CUEW_SUCCESS: i32 = 0;
pub const CUEW_ERROR_OPEN_FAILED: i32 = -1;
pub const CUEW_ERROR_ATEXIT_FAILED: i32 = -2;
pub const CUEW_INIT_CUDA: u32 = 1;
pub const CUEW_INIT_NVRTC: u32 = 2;
/// Symbols resolved from the CUDA driver library, in upstream order.
pub const CUDA_SYMBOLS: &[&str] = &[
    "name",
    "cuDriverGetVersion",
    "cuGetErrorString",
    "cuGetErrorName",
    "cuInit",
    "cuDeviceGet",
    "cuDeviceGetCount",
    "cuDeviceGetName",
    "cuDeviceGetUuid",
    "cuDeviceTotalMem_v2",
    "cuDeviceGetAttribute",
    "cuDeviceGetProperties",
    "cuDeviceComputeCapability",
    "cuDevicePrimaryCtxRetain",
    "cuDevicePrimaryCtxRelease",
    "cuDevicePrimaryCtxSetFlags",
    "cuDevicePrimaryCtxGetState",
    "cuDevicePrimaryCtxReset",
    "cuCtxCreate_v2",
    "cuCtxDestroy_v2",
    "cuCtxPushCurrent_v2",
    "cuCtxPopCurrent_v2",
    "cuCtxSetCurrent",
    "cuCtxGetCurrent",
    "cuCtxGetDevice",
    "cuCtxGetFlags",
    "cuCtxSynchronize",
    "cuCtxSetLimit",
    "cuCtxGetLimit",
    "cuCtxGetCacheConfig",
    "cuCtxSetCacheConfig",
    "cuCtxGetSharedMemConfig",
    "cuCtxSetSharedMemConfig",
    "cuCtxGetApiVersion",
    "cuCtxGetStreamPriorityRange",
    "cuCtxAttach",
    "cuCtxDetach",
    "cuModuleLoad",
    "cuModuleLoadData",
    "cuModuleLoadDataEx",
    "cuModuleLoadFatBinary",
    "cuModuleUnload",
    "cuModuleGetFunction",
    "cuModuleGetGlobal_v2",
    "cuModuleGetTexRef",
    "cuModuleGetSurfRef",
    "cuLinkCreate_v2",
    "cuLinkAddData_v2",
    "cuLinkAddFile_v2",
    "cuLinkComplete",
    "cuLinkDestroy",
    "cuMemGetInfo_v2",
    "cuMemAlloc_v2",
    "cuMemAllocPitch_v2",
    "cuMemFree_v2",
    "cuMemGetAddressRange_v2",
    "cuMemAllocHost_v2",
    "cuMemFreeHost",
    "cuMemHostAlloc",
    "cuMemHostGetDevicePointer_v2",
    "cuMemHostGetFlags",
    "cuMemAllocManaged",
    "cuDeviceGetByPCIBusId",
    "cuDeviceGetPCIBusId",
    "cuIpcGetEventHandle",
    "cuIpcOpenEventHandle",
    "cuIpcGetMemHandle",
    "cuIpcOpenMemHandle",
    "cuIpcCloseMemHandle",
    "cuMemHostRegister_v2",
    "cuMemHostUnregister",
    "cuMemcpy",
    "cuMemcpyPeer",
    "cuMemcpyHtoD_v2",
    "cuMemcpyDtoH_v2",
    "cuMemcpyDtoD_v2",
    "cuMemcpyDtoA_v2",
    "cuMemcpyAtoD_v2",
    "cuMemcpyHtoA_v2",
    "cuMemcpyAtoH_v2",
    "cuMemcpyAtoA_v2",
    "cuMemcpy2D_v2",
    "cuMemcpy2DUnaligned_v2",
    "cuMemcpy3D_v2",
    "cuMemcpy3DPeer",
    "cuMemcpyAsync",
    "cuMemcpyPeerAsync",
    "cuMemcpyHtoDAsync_v2",
    "cuMemcpyDtoHAsync_v2",
    "cuMemcpyDtoDAsync_v2",
    "cuMemcpyHtoAAsync_v2",
    "cuMemcpyAtoHAsync_v2",
    "cuMemcpy2DAsync_v2",
    "cuMemcpy3DAsync_v2",
    "cuMemcpy3DPeerAsync",
    "cuMemsetD8_v2",
    "cuMemsetD16_v2",
    "cuMemsetD32_v2",
    "cuMemsetD2D8_v2",
    "cuMemsetD2D16_v2",
    "cuMemsetD2D32_v2",
    "cuMemsetD8Async",
    "cuMemsetD16Async",
    "cuMemsetD32Async",
    "cuMemsetD2D8Async",
    "cuMemsetD2D16Async",
    "cuMemsetD2D32Async",
    "cuArrayCreate_v2",
    "cuArrayGetDescriptor_v2",
    "cuArrayDestroy",
    "cuArray3DCreate_v2",
    "cuArray3DGetDescriptor_v2",
    "cuMipmappedArrayCreate",
    "cuMipmappedArrayGetLevel",
    "cuMipmappedArrayDestroy",
    "cuPointerGetAttribute",
    "cuMemPrefetchAsync",
    "cuMemAdvise",
    "cuMemRangeGetAttribute",
    "cuMemRangeGetAttributes",
    "cuPointerSetAttribute",
    "cuPointerGetAttributes",
    "cuStreamCreate",
    "cuStreamCreateWithPriority",
    "cuStreamGetPriority",
    "cuStreamGetFlags",
    "cuStreamGetCtx",
    "cuStreamWaitEvent",
    "cuStreamAddCallback",
    "cuStreamAttachMemAsync",
    "cuStreamQuery",
    "cuStreamSynchronize",
    "cuStreamDestroy_v2",
    "cuEventCreate",
    "cuEventRecord",
    "cuEventQuery",
    "cuEventSynchronize",
    "cuEventDestroy_v2",
    "cuEventElapsedTime",
    "cuStreamWaitValue32",
    "cuStreamWaitValue64",
    "cuStreamWriteValue32",
    "cuStreamWriteValue64",
    "cuStreamBatchMemOp",
    "cuFuncGetAttribute",
    "cuFuncSetAttribute",
    "cuFuncSetCacheConfig",
    "cuFuncSetSharedMemConfig",
    "cuLaunchKernel",
    "cuLaunchCooperativeKernel",
    "cuLaunchCooperativeKernelMultiDevice",
    "cuFuncSetBlockShape",
    "cuFuncSetSharedSize",
    "cuParamSetSize",
    "cuParamSeti",
    "cuParamSetf",
    "cuParamSetv",
    "cuLaunch",
    "cuLaunchGrid",
    "cuLaunchGridAsync",
    "cuParamSetTexRef",
    "cuOccupancyMaxActiveBlocksPerMultiprocessor",
    "cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags",
    "cuOccupancyMaxPotentialBlockSize",
    "cuOccupancyMaxPotentialBlockSizeWithFlags",
    "cuTexRefSetArray",
    "cuTexRefSetMipmappedArray",
    "cuTexRefSetAddress_v2",
    "cuTexRefSetAddress2D_v3",
    "cuTexRefSetFormat",
    "cuTexRefSetAddressMode",
    "cuTexRefSetFilterMode",
    "cuTexRefSetMipmapFilterMode",
    "cuTexRefSetMipmapLevelBias",
    "cuTexRefSetMipmapLevelClamp",
    "cuTexRefSetMaxAnisotropy",
    "cuTexRefSetBorderColor",
    "cuTexRefSetFlags",
    "cuTexRefGetAddress_v2",
    "cuTexRefGetArray",
    "cuTexRefGetMipmappedArray",
    "cuTexRefGetAddressMode",
    "cuTexRefGetFilterMode",
    "cuTexRefGetFormat",
    "cuTexRefGetMipmapFilterMode",
    "cuTexRefGetMipmapLevelBias",
    "cuTexRefGetMipmapLevelClamp",
    "cuTexRefGetMaxAnisotropy",
    "cuTexRefGetBorderColor",
    "cuTexRefGetFlags",
    "cuTexRefCreate",
    "cuTexRefDestroy",
    "cuSurfRefSetArray",
    "cuSurfRefGetArray",
    "cuTexObjectCreate",
    "cuTexObjectDestroy",
    "cuTexObjectGetResourceDesc",
    "cuTexObjectGetTextureDesc",
    "cuTexObjectGetResourceViewDesc",
    "cuSurfObjectCreate",
    "cuSurfObjectDestroy",
    "cuSurfObjectGetResourceDesc",
    "cuDeviceCanAccessPeer",
    "cuCtxEnablePeerAccess",
    "cuCtxDisablePeerAccess",
    "cuDeviceGetP2PAttribute",
    "cuGraphicsUnregisterResource",
    "cuGraphicsSubResourceGetMappedArray",
    "cuGraphicsResourceGetMappedMipmappedArray",
    "cuGraphicsResourceGetMappedPointer_v2",
    "cuGraphicsResourceSetMapFlags_v2",
    "cuGraphicsMapResources",
    "cuGraphicsUnmapResources",
    "cuGetExportTable",
    "cuGraphicsGLRegisterBuffer",
    "cuGraphicsGLRegisterImage",
    "cuGLGetDevices_v2",
    "cuGLCtxCreate_v2",
    "cuGLInit",
    "cuGLRegisterBufferObject",
    "cuGLMapBufferObject_v2",
    "cuGLUnmapBufferObject",
    "cuGLUnregisterBufferObject",
    "cuGLSetBufferObjectMapFlags",
    "cuGLMapBufferObjectAsync_v2",
    "cuGLUnmapBufferObjectAsync",
    "cuImportExternalMemory",
    "cuExternalMemoryGetMappedBuffer",
    "cuExternalMemoryGetMappedMipmappedArray",
    "cuDestroyExternalMemory",
];
/// Symbols resolved from the NVRTC library.
pub const NVRTC_SYMBOLS: &[&str] = &[
    "name",
    "nvrtcGetErrorString",
    "nvrtcVersion",
    "nvrtcCreateProgram",
    "nvrtcDestroyProgram",
    "nvrtcCompileProgram",
    "nvrtcGetPTXSize",
    "nvrtcGetPTX",
    "nvrtcGetProgramLogSize",
    "nvrtcGetProgramLog",
    "nvrtcAddNameExpression",
    "nvrtcGetLoweredName",
];
pub fn cuda_library_candidates() -> Vec<&'static str> {
    if cfg!(windows) { vec!["nvcuda.dll"] }
    else if cfg!(target_os = "macos") {
        vec!["libcuda.dylib", "/usr/local/cuda/lib/libcuda.dylib"] }
    else { vec!["libcuda.so", "libcuda.so.1",
        "/usr/local/cuda/lib64/libcuda.so", "/usr/local/cuda/lib/libcuda.so"] }
}
pub fn nvrtc_library_candidates() -> Vec<&'static str> {
    if cfg!(windows) { vec!["nvrtc64.dll", "nvrtc.dll"] }
    else if cfg!(target_os = "macos") {
        vec!["libnvrtc.dylib", "/usr/local/cuda/lib/libnvrtc.dylib"] }
    else { vec!["libnvrtc.so", "/usr/local/cuda/lib64/libnvrtc.so",
        "/usr/local/cuda/lib/libnvrtc.so"] }
}
/// First existing candidate (dynamic_library_open_find upstream).
pub fn find_library(candidates: &[&str]) -> Option<PathBuf> {
    candidates.iter().map(PathBuf::from).find(|p| {
        // Bare sonames are searched by the loader, not the filesystem.
        p.components().count() == 1 || p.exists() })
}
#[derive(Clone, Debug, Default)]
pub struct CuewLoader {
    cuda_initialized: bool, nvrtc_initialized: bool,
    cuda_result: i32, nvrtc_result: i32,
    resolved_cuda: HashSet<String>, resolved_nvrtc: HashSet<String>,
}
impl CuewLoader {
    pub fn new() -> Self { Self::default() }
    /// cuewCudaInit with an injected symbol resolver (the dlopen step).
    pub fn cuew_cuda_init(&mut self, resolve: &dyn Fn(&str) -> bool) -> i32 {
        if self.cuda_initialized { return self.cuda_result; }
        self.cuda_initialized = true;
        if find_library(&cuda_library_candidates()).is_none() {
            self.cuda_result = CUEW_ERROR_OPEN_FAILED; return self.cuda_result;
        }
        // cuDriverGetVersion is the checked symbol upstream.
        if !resolve("cuDriverGetVersion") {
            self.cuda_result = CUEW_ERROR_OPEN_FAILED; return self.cuda_result;
        }
        for sym in CUDA_SYMBOLS {
            if resolve(sym) { self.resolved_cuda.insert(sym.to_string()); }
        }
        self.cuda_result = CUEW_SUCCESS; self.cuda_result
    }
    pub fn cuew_nvrtc_init(&mut self, resolve: &dyn Fn(&str) -> bool) -> i32 {
        if self.nvrtc_initialized { return self.nvrtc_result; }
        self.nvrtc_initialized = true;
        if find_library(&nvrtc_library_candidates()).is_none() {
            self.nvrtc_result = CUEW_ERROR_OPEN_FAILED; return self.nvrtc_result;
        }
        for sym in NVRTC_SYMBOLS {
            if resolve(sym) { self.resolved_nvrtc.insert(sym.to_string()); }
        }
        self.nvrtc_result = CUEW_SUCCESS; self.nvrtc_result
    }
    pub fn cuew_init(&mut self, flags: u32, resolve: &dyn Fn(&str) -> bool) -> i32 {
        if flags & CUEW_INIT_CUDA != 0 {
            let r = self.cuew_cuda_init(resolve);
            if r != CUEW_SUCCESS { return r; }
        }
        if flags & CUEW_INIT_NVRTC != 0 {
            let r = self.cuew_nvrtc_init(resolve);
            if r != CUEW_SUCCESS { return r; }
        }
        CUEW_SUCCESS
    }
    pub fn cuew_cuda_exit(&mut self) {
        self.cuda_initialized = false; self.resolved_cuda.clear(); }
    pub fn cuew_exit_nvrtc(&mut self) {
        self.nvrtc_initialized = false; self.resolved_nvrtc.clear(); }
    pub fn has_cuda_symbol(&self, name: &str) -> bool { self.resolved_cuda.contains(name) }
    pub fn has_nvrtc_symbol(&self, name: &str) -> bool { self.resolved_nvrtc.contains(name) }
    pub fn missing_cuda_symbols(&self) -> Vec<&'static str> {
        CUDA_SYMBOLS.iter().copied()
            .filter(|s| !self.resolved_cuda.contains(*s)).collect() }
}
/// cuewErrorString for the common result codes.
pub fn cuew_error_string(result: i32) -> &'static str { match result {
    0 => "No errors", 1 => "Invalid value", 2 => "Out of memory",
    3 => "Driver not initialized", 4 => "Driver deinitialized",
    100 => "No CUDA-capable device available", 101 => "Invalid device",
    200 => "Invalid kernel image", 201 => "Invalid context",
    202 => "Context already current", 205 => "Map failed",
    206 => "Unmap failed", 209 => "No binary for GPU",
    214 => "Uncorrectable ECC error detected", 218 => "Invalid ptx",
    300 => "Invalid source", 301 => "File not found",
    400 => "Invalid handle", 500 => "Not found", 600 => "CUDA not ready",
    700 => "Illegal address", 701 => "Launch exceeded resources",
    702 => "Launch exceeded timeout", 719 => "Launch failed",
    800 => "Not permitted", 801 => "Not supported", 999 => "Unknown error",
    _ => "Unknown CUDA error value" } }
pub fn path_join(a: &Path, b: &str) -> PathBuf { a.join(b) }
pub fn path_exists(p: &Path) -> bool { p.exists() }
pub fn compiler_default_dirs() -> Vec<&'static str> {
    if cfg!(windows) { vec!["C:/CUDA/bin",
        "C:/Program Files/NVIDIA GPU Computing Toolkit/CUDA/v10.1/bin"] }
    else { vec!["/Developer/NVIDIA/CUDA-5.0/bin", "/usr/local/cuda-5.0/bin",
        "/usr/local/cuda/bin", "/Developer/NVIDIA/CUDA-6.0/bin",
        "/usr/local/cuda-6.0/bin", "/Developer/NVIDIA/CUDA-5.5/bin",
        "/usr/local/cuda-5.5/bin"] }
}
/// cuewCompilerPath: CUDA_BIN_PATH, then defaults, then PATH lookup.
pub fn cuew_compiler_path() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "nvcc.exe" } else { "nvcc" };
    if let Ok(bin) = std::env::var("CUDA_BIN_PATH") {
        let p = path_join(Path::new(&bin), exe);
        if path_exists(&p) { return Some(p); }
    }
    for dir in compiler_default_dirs() {
        let p = path_join(Path::new(dir), exe);
        if path_exists(&p) { return Some(p); }
    }
    if let Ok(paths) = std::env::var("PATH") {
        for dir in std::env::split_paths(&paths) {
            let p = dir.join(exe);
            if path_exists(&p) { return Some(p); }
        }
    }
    None
}
/// Parse `Cuda compilation tools, release X.Y` -> 10*X+Y (cuewCompilerVersion).
pub fn parse_compiler_version(output: &str) -> i32 {
    let marker = "Cuda compilation tools, release ";
    let Some(at) = output.find(marker) else { return 0 };
    let rest = &output[at+marker.len()..];
    let mut parts = rest.splitn(2, '.');
    let major: i32 = parts.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let minor: i32 = parts.next()
        .and_then(|s| s.chars().take_while(|c| c.is_ascii_digit())
            .collect::<String>().parse().ok()).unwrap_or(0);
    if major == 0 { 0 } else { 10*major + minor }
}
pub fn cuew_nvrtc_version(major: i32, minor: i32) -> i32 {
    if major <= 0 { 0 } else { 10*major + minor } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn loader_and_versions() {
        let mut l = CuewLoader::new();
        assert_eq!(l.cuew_init(CUEW_INIT_CUDA|CUEW_INIT_NVRTC, &|_| true), CUEW_SUCCESS);
        assert!(l.has_cuda_symbol("cuInit"));
        assert!(l.missing_cuda_symbols().is_empty());
        assert_eq!(parse_compiler_version(
            "Cuda compilation tools, release 11.8, V11.8.89"), 118);
        assert_eq!(cuew_error_string(0), "No errors");
    } }
