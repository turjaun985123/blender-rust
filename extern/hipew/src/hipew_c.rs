//! Rust port of `extern/hipew/src/hipew.c` (HIP dynamic loader).
//! Third-party license: Apache-2.0 (Copyright 2011-2023 Blender Foundation).
//! The C globals become a symbol table resolved through an injected loader
//! trait (dlopen/dlsym FFI stays with the caller, so no unsafe here);
//! checked symbols assert in C, here a missing one is reported by name.
//! Unported C body: Windows GetFileVersionInfo old-driver probe (its version
//! comparison is ported as `is_old_driver_version`), atexit registration,
//! and popen execution (injected runner instead).
#![allow(dead_code)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "extern/hipew/src/hipew.c";
pub const ORIGINAL_LINES: u32 = 594;
pub const STATUS: &str = "written-partial: Windows GetFileVersionInfo probe, atexit and popen execution unported (injected)";

pub const HIPEW_SUCCESS: i32 = 0;
pub const HIPEW_ERROR_OPEN_FAILED: i32 = -1;
pub const HIPEW_ERROR_ATEXIT_FAILED: i32 = -2;
pub const HIPEW_ERROR_OLD_DRIVER: i32 = -3;
pub const HIPEW_INIT_HIP: u32 = 1;

/// Symbols resolved with HIP_LIBRARY_FIND_CHECKED (assert non-null in C).
pub const CHECKED_SYMBOLS: &[&str] = &[
    "hipGetDevicePropertiesR0600", "hipGetErrorName", "hipGetErrorString", "hipGetLastError",
    "hipInit", "hipDriverGetVersion", "hipRuntimeGetVersion", "hipGetDevice",
    "hipGetDeviceCount", "hipDeviceGet", "hipDeviceGetName", "hipDeviceGetAttribute",
    "hipDeviceComputeCapability", "hipDevicePrimaryCtxRetain", "hipDevicePrimaryCtxRelease", "hipDevicePrimaryCtxSetFlags",
    "hipDevicePrimaryCtxGetState", "hipDevicePrimaryCtxReset", "hipCtxCreate", "hipCtxDestroy",
    "hipCtxPushCurrent", "hipCtxPopCurrent", "hipCtxSetCurrent", "hipCtxGetCurrent",
    "hipCtxGetDevice", "hipCtxGetFlags", "hipCtxSynchronize", "hipDeviceSynchronize",
    "hipCtxGetCacheConfig", "hipCtxSetCacheConfig", "hipCtxGetSharedMemConfig", "hipCtxSetSharedMemConfig",
    "hipCtxGetApiVersion", "hipModuleLoad", "hipModuleLoadData", "hipModuleLoadDataEx",
    "hipModuleUnload", "hipModuleGetFunction", "hipModuleGetGlobal", "hipModuleGetTexRef",
    "hipMemGetInfo", "hipMalloc", "hipMemAllocPitch", "hipFree",
    "hipMemGetAddressRange", "hipHostMalloc", "hipHostFree", "hipHostRegister",
    "hipHostGetDevicePointer", "hipHostGetFlags", "hipHostUnregister", "hipMallocManaged",
    "hipDeviceGetByPCIBusId", "hipDeviceGetPCIBusId", "hipMemcpy", "hipMemcpyPeer",
    "hipMemcpyHtoD", "hipMemcpyDtoH", "hipMemcpyDtoD", "hipMemcpyParam2D",
    "hipDrvMemcpy3D", "hipMemcpyHtoDAsync", "hipMemcpyDtoHAsync", "hipMemcpyDtoDAsync",
    "hipDrvMemcpy2DUnaligned", "hipMemcpyParam2DAsync", "hipDrvMemcpy3DAsync", "hipMemset",
    "hipMemsetD8", "hipMemsetD16", "hipMemsetD32", "hipMemsetD8Async",
    "hipMemsetD16Async", "hipMemsetD32Async", "hipArrayCreate", "hipArrayDestroy",
    "hipArray3DCreate", "hipPointerGetAttributes", "hipStreamCreate", "hipStreamCreateWithFlags",
    "hipStreamCreateWithPriority", "hipStreamGetPriority", "hipStreamGetFlags", "hipStreamWaitEvent",
    "hipStreamAddCallback", "hipStreamQuery", "hipStreamSynchronize", "hipStreamDestroy",
    "hipEventCreateWithFlags", "hipEventRecord", "hipEventQuery", "hipEventSynchronize",
    "hipEventDestroy", "hipEventElapsedTime", "hipFuncGetAttribute", "hipFuncSetCacheConfig",
    "hipModuleLaunchKernel", "hipModuleOccupancyMaxPotentialBlockSize", "hipTexRefSetArray", "hipTexRefSetAddress",
    "hipTexRefSetAddress2D", "hipTexRefSetFormat", "hipTexRefSetAddressMode", "hipTexRefSetFilterMode",
    "hipTexRefSetFlags", "hipTexRefGetAddress", "hipTexRefGetAddressMode", "hipTexObjectCreate",
    "hipTexObjectDestroy", "hipDeviceCanAccessPeer", "hipCtxEnablePeerAccess", "hipCtxDisablePeerAccess",
    "hipDeviceGetP2PAttribute", "hipGraphicsUnregisterResource", "hipGraphicsMapResources", "hipGraphicsUnmapResources",
    "hipGraphicsResourceGetMappedPointer", "hipGraphicsGLRegisterBuffer", "hipGLGetDevices", "hipImportExternalMemory",
    "hipExternalMemoryGetMappedBuffer", "hipDestroyExternalMemory",
];
/// Symbols resolved with HIP_LIBRARY_FIND (may stay null).
pub const UNCHECKED_SYMBOLS: &[&str] = &["hipDeviceGetLimit", "hipDeviceSetLimit"];
/// Declared globals the original never resolves in hipewHipInit
/// (occupancy variants, hipTexRefGetArray, all hiprtc entry points).
pub const UNRESOLVED_GLOBALS: &[&str] = &[
    "hipDrvOccupancyMaxActiveBlocksPerMultiprocessor", "hipDrvOccupancyMaxActiveBlocksPerMultiprocessorWithFlags", "hipTexRefGetArray", "hiprtcGetErrorString",
    "hiprtcAddNameExpression", "hiprtcCompileProgram", "hiprtcCreateProgram", "hiprtcDestroyProgram",
    "hiprtcGetLoweredName", "hiprtcGetProgramLog", "hiprtcGetProgramLogSize", "hiprtcGetBitcode",
    "hiprtcGetBitcodeSize", "hiprtcGetCode", "hiprtcGetCodeSize", "hiprtcLinkCreate",
    "hiprtcLinkAddFile", "hiprtcLinkAddData", "hiprtcLinkComplete", "hiprtcLinkDestroy",
];
/// Graphics symbols are only checked on Windows in the original.
pub const WINDOWS_ONLY_CHECKED: &[&str] = &[
    "hipGraphicsUnregisterResource", "hipGraphicsMapResources",
    "hipGraphicsUnmapResources", "hipGraphicsResourceGetMappedPointer",
    "hipGraphicsGLRegisterBuffer", "hipGLGetDevices",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform { Windows, Apple, Linux }
pub const PLATFORM: Platform = if cfg!(windows) {
    Platform::Windows
} else if cfg!(target_os = "macos") {
    Platform::Apple
} else {
    Platform::Linux
};
pub fn hip_library_paths(platform: Platform) -> &'static [&'static str] {
    match platform {
        Platform::Windows => &["amdhip64_7.dll", "amdhip64_6.dll"],
        Platform::Apple => &[""],
        Platform::Linux => &[
            "libamdhip64.so", "libamdhip64.so.7", "/opt/rocm/lib/libamdhip64.so.7",
            "/opt/rocm/hip/lib/libamdhip64.so.7", "libamdhip64.so.6",
            "/opt/rocm/lib/libamdhip64.so.6", "/opt/rocm/hip/lib/libamdhip64.so.6",
        ],
    }
}

/// Loader abstraction over util.h's dynamic_library_* macros.
/// Handles/addresses are integers; 0 is null.
pub trait HipLoader {
    fn open(&mut self, path: &str) -> usize;
    fn close(&mut self, lib: usize);
    fn find(&mut self, lib: usize, symbol: &str) -> usize;
}
pub fn dynamic_library_open_find<L: HipLoader>(loader: &mut L, paths: &[&str]) -> usize {
    for path in paths {
        let lib = loader.open(path);
        if lib != 0 { return lib; }
    }
    0
}
/// hipewHasOldDriver's comparison: older than Radeon Pro 21.Q4
/// (file version LS fields below 3354.13).
pub fn is_old_driver_version(file_version_ls: u32) -> bool {
    let hi = (file_version_ls >> 16) & 0xffff;
    let lo = file_version_ls & 0xffff;
    hi < 3354 || (hi == 3354 && lo < 13)
}
pub const VS_FIXED_FILE_INFO_SIGNATURE: u32 = 0xfeef_04bd;

#[derive(Default, Debug)]
pub struct HipewState {
    initialized: bool,
    result: i32,
    hip_lib: usize,
    pub symbols: BTreeMap<String, usize>,
}
impl HipewState {
    pub fn new() -> Self { Self::default() }
    pub fn is_initialized(&self) -> bool { self.initialized }
    pub fn symbol(&self, name: &str) -> usize {
        self.symbols.get(name).copied().unwrap_or(0)
    }
    /// hipewHipExit: close and forget the library, ignoring errors.
    pub fn hip_exit<L: HipLoader>(&mut self, loader: &mut L) {
        if self.hip_lib != 0 {
            loader.close(self.hip_lib);
            self.hip_lib = 0;
        }
    }
    /// hipewHipInit. `register_atexit` stands in for atexit(hipewHipExit);
    /// `old_driver` is the Windows probe result (false elsewhere).
    /// A missing checked symbol returns HIPEW_ERROR_OPEN_FAILED with the
    /// symbol named in `missing` (C asserted instead).
    pub fn hip_init<L: HipLoader>(
        &mut self,
        loader: &mut L,
        platform: Platform,
        register_atexit: impl FnOnce() -> bool,
        old_driver: bool,
        missing: &mut Option<String>,
    ) -> i32 {
        if self.initialized { return self.result; }
        self.initialized = true;
        if !register_atexit() {
            self.result = HIPEW_ERROR_ATEXIT_FAILED;
            return self.result;
        }
        if platform == Platform::Windows && old_driver {
            self.result = HIPEW_ERROR_OLD_DRIVER;
            return self.result;
        }
        self.hip_lib = dynamic_library_open_find(loader, hip_library_paths(platform));
        if self.hip_lib == 0 {
            self.result = HIPEW_ERROR_OPEN_FAILED;
            return self.result;
        }
        for &name in CHECKED_SYMBOLS {
            if platform != Platform::Windows && WINDOWS_ONLY_CHECKED.contains(&name) {
                continue;
            }
            let addr = loader.find(self.hip_lib, name);
            if addr == 0 {
                *missing = Some(name.to_string());
                self.result = HIPEW_ERROR_OPEN_FAILED;
                return self.result;
            }
            self.symbols.insert(name.to_string(), addr);
        }
        for &name in UNCHECKED_SYMBOLS {
            let addr = loader.find(self.hip_lib, name);
            self.symbols.insert(name.to_string(), addr);
        }
        self.result = HIPEW_SUCCESS;
        self.result
    }
    /// hipewInit(flags).
    pub fn init<L: HipLoader>(
        &mut self,
        flags: u32,
        loader: &mut L,
        platform: Platform,
        register_atexit: impl FnOnce() -> bool,
        old_driver: bool,
        missing: &mut Option<String>,
    ) -> i32 {
        if flags & HIPEW_INIT_HIP != 0 {
            return self.hip_init(loader, platform, register_atexit, old_driver, missing);
        }
        HIPEW_SUCCESS
    }
}

/// hipewErrorString: hipError_t value -> message (default arm included).
pub fn hipew_error_string(result: i32) -> &'static str {
    match result {
        0 => "No errors",
        1 => "Invalid value",
        2 => "Out of memory",
        3 => "Driver not initialized",
        4 => "Driver deinitialized",
        5 => "Profiler disabled",
        6 => "Profiler not initialized",
        7 => "Profiler already started",
        8 => "Profiler already stopped",
        100 => "No HIP-capable device available",
        101 => "Invalid device",
        200 => "Invalid kernel image",
        201 => "Invalid context",
        202 => "Context already current",
        205 => "Map failed",
        206 => "Unmap failed",
        207 => "Array is mapped",
        208 => "Already mapped",
        209 => "No binary for GPU",
        210 => "Already acquired",
        211 => "Not mapped",
        212 => "Mapped resource not available for access as an array",
        213 => "Mapped resource not available for access as a pointer",
        214 => "Uncorrectable ECC error detected",
        215 => "hipLimit_t not supported by device",
        216 => "Context already in use",
        217 => "Peer access unsupported",
        218 => "Invalid ptx",
        219 => "Invalid graphics context",
        300 => "Invalid source",
        301 => "File not found",
        302 => "Link to a shared object failed to resolve",
        303 => "Shared object initialization failed",
        304 => "Operating system",
        400 => "Invalid handle",
        500 => "Not found",
        600 => "HIP not ready",
        700 => "Illegal address",
        701 => "Launch exceeded resources",
        702 => "Launch exceeded timeout",
        704 => "Peer access already enabled",
        705 => "Peer access not enabled",
        708 => "Primary context active",
        710 => "Assert",
        712 => "Host memory already registered",
        713 => "Host memory not registered",
        719 => "Launch failed",
        720 => "Cooperative launch too large",
        801 => "Not supported",
        999 => "Unknown error",
        _ => "Unknown HIP error value",
    }
}

pub fn path_join(path1: &str, path2: &str, windows: bool) -> String {
    let sep = if windows { '\\' } else { '/' };
    format!("{path1}{sep}{path2}")
}
pub fn path_exists(path: &str) -> bool { Path::new(path).exists() }

/// hipewCompilerPath logic with environment/filesystem/which injected.
/// Windows: $HIP_ROCCLR_HOME/bin/hipcc via perl, else `where hipcc`.
/// POSIX: opt/rocm/hip/bin/hipcc (relative, as in the original — a known
/// quirk preserved), else `which hipcc` yielding plain "hipcc".
pub fn hipew_compiler_path(
    windows: bool,
    hip_roccr_home: Option<&str>,
    exists: impl Fn(&str) -> bool,
    which_output: Option<&str>,
) -> Option<String> {
    if windows {
        if let Some(home) = hip_roccr_home {
            let hipcc = path_join(home, "bin/hipcc", true);
            if exists(&hipcc) {
                return Some(format!("perl {hipcc}"));
            }
        }
    } else {
        let hipcc = path_join("opt/rocm/hip/bin", "hipcc", false);
        if exists(&hipcc) {
            return Some(hipcc);
        }
    }
    match which_output {
        Some(out) if !out.is_empty() => Some("hipcc".to_string()),
        _ => None,
    }
}
pub fn compiler_path_from_env() -> Option<String> {
    let home = std::env::var("HIP_ROCCLR_HOME").ok();
    hipew_compiler_path(cfg!(windows), home.as_deref(), path_exists, None)
        .or_else(|| {
            let _ = PathBuf::new();
            None
        })
}
/// hipewCompilerVersion: the original runs `"<path>" --version`, scans for
/// the "Hip compilation tools, release " marker, then unconditionally
/// returns 40 (parsing was never finished). Preserved faithfully: 0 when
/// no compiler / the command fails, else 40.
pub const COMPILER_VERSION_MARKER: &str = "Hip compilation tools, release ";
pub fn hipew_compiler_version(
    path: Option<&str>,
    run_version: impl FnOnce(&str) -> Option<String>,
) -> i32 {
    let Some(path) = path else { return 0 };
    let command = format!("\"{path}\" --version");
    match run_version(&command) {
        None => 0,
        Some(_output) => 40,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake { fail_symbol: Option<&'static str> }
    impl HipLoader for Fake {
        fn open(&mut self, path: &str) -> usize {
            if path.contains("amdhip64") { 5 } else { 0 }
        }
        fn close(&mut self, _lib: usize) {}
        fn find(&mut self, _lib: usize, symbol: &str) -> usize {
            if Some(symbol) == self.fail_symbol { 0 } else { 42 }
        }
    }
    #[test]
    fn init_and_strings() {
        let mut st = HipewState::new();
        let mut missing = None;
        let r = st.init(HIPEW_INIT_HIP, &mut Fake { fail_symbol: None },
                        Platform::Linux, || true, false, &mut missing);
        assert_eq!(r, HIPEW_SUCCESS);
        assert_eq!(st.symbol("hipInit"), 42);
        // Second init is a no-op returning the cached result.
        assert_eq!(st.init(HIPEW_INIT_HIP, &mut Fake { fail_symbol: Some("hipInit") },
                           Platform::Linux, || false, true, &mut missing), HIPEW_SUCCESS);
        let mut st2 = HipewState::new();
        assert_eq!(st2.init(HIPEW_INIT_HIP, &mut Fake { fail_symbol: Some("hipMalloc") },
                            Platform::Linux, || true, false, &mut missing),
                   HIPEW_ERROR_OPEN_FAILED);
        assert_eq!(missing.as_deref(), Some("hipMalloc"));
        assert_eq!(hipew_error_string(0), "No errors");
        assert_eq!(hipew_error_string(12345), "Unknown HIP error value");
        assert!(is_old_driver_version((3354 << 16) | 12));
        assert!(!is_old_driver_version((3354 << 16) | 13));
        assert_eq!(hipew_compiler_path(false, None, |_| false, Some("/usr/bin/hipcc\n"))
                   .as_deref(), Some("hipcc"));
        assert_eq!(hipew_compiler_version(Some("hipcc"), |_| Some("x".into())), 40);
        assert_eq!(hipew_compiler_version(None, |_| Some("x".into())), 0);
        assert!(CHECKED_SYMBOLS.len() > 100);
    }
}
