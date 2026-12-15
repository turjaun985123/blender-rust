//! Rust port of `intern/cycles/device/cuda/device_impl.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/device_impl.cpp";
pub const ORIGINAL_LINES: u32 = 1165;
pub const STATUS: &str = "written-partial: native CUDA context/module/memory/texture calls and nvcc subprocess compilation omitted; support/peer gating, compile flags and cubin/ptx path selection, kernel-load gating, memory-type dispatch, shared-memory fallback, image pitch/copy parameters and graphics-interop decision modelled over stand-ins";

/// Precompiled kernels ship as cubins; presence is the directory.
pub fn have_precompiled_kernels(cubins_path_exists: bool) -> bool {
    cubins_path_exists
}

pub fn get_bvh_layout_mask() -> i32 {
    1 << 1
}

/// Only sm_50 and above are supported.
pub fn support_device(compute_major: i32) -> bool {
    compute_major >= 5
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerKind {
    Cuda,
    Optix,
    Other,
}

/// Peer access: different CUDA/OptiX device, access both ways, then
/// enable in both directions (already-enabled is not an error).
pub fn check_peer_access(
    same_device: bool,
    peer_kind: PeerKind,
    can_access_peer: bool,
    peer_can_access: bool,
    enable_ok: bool,
    peer_enable_ok: bool,
) -> bool {
    if same_device || peer_kind == PeerKind::Other {
        return false;
    }
    if !can_access_peer || !peer_can_access {
        return false;
    }
    enable_ok && peer_enable_ok
}

pub fn use_adaptive_compilation(debug_flag: bool) -> bool {
    debug_flag
}

/// Common nvcc flags: architecture, include path, adaptive feature
/// define, environment extras, NanoVDB/debug defines.
pub fn compile_kernel_get_common_cflags(
    major: i32,
    minor: i32,
    include_path: &str,
    adaptive: bool,
    kernel_features: u64,
    extra_cflags: Option<&str>,
    with_nanovdb: bool,
    with_debug: bool,
) -> String {
    let mut cflags = format!("-arch=sm_{major}{minor} -I\"{include_path}\"");
    if adaptive {
        cflags += &format!(" -D__KERNEL_FEATURES__={kernel_features}");
    }
    if let Some(extra) = extra_cflags {
        cflags += " ";
        cflags += extra;
    }
    if with_nanovdb {
        cflags += " -DWITH_NANOVDB";
    }
    if with_debug {
        cflags += " -DWITH_CYCLES_DEBUG";
    }
    cflags
}

/// Where a kernel binary comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum KernelBinary {
    PrecompiledCubin(String),
    PrecompiledPtx(String),
    LocallyCompiled(String),
    NeedsCompile(String),
    Unavailable,
}

/// Kernel binary selection: precompiled cubin/ptx for the closest
/// supported architecture when not adaptive-compiling, else a local
/// cache file keyed by source+cflags hash, else compile with nvcc
/// (which must exist and be new enough).
#[allow(clippy::too_many_arguments)]
pub fn compile_kernel_decision(
    name: &str,
    optix: bool,
    major: i32,
    minor: i32,
    adaptive: bool,
    precompiled_cubin_exists: bool,
    precompiled_ptx_exists: bool,
    local_cache_exists: bool,
    have_precompiled: bool,
    nvcc_found: bool,
    nvcc_version: i32,
    kernel_md5: &str,
) -> KernelBinary {
    if !adaptive {
        if precompiled_cubin_exists {
            return KernelBinary::PrecompiledCubin(format!("lib/{name}_sm_{major}{minor}.cubin.zst"));
        }
        if precompiled_ptx_exists {
            return KernelBinary::PrecompiledPtx(format!("lib/{name}_sm_{major}0.ptx"));
        }
    }
    let arch = if optix { "compute" } else { "sm" };
    let ext = if optix { "ptx" } else { "cubin" };
    let local = format!("cycles_{name}_{arch}_{major}{minor}_{kernel_md5}.{ext}");
    if local_cache_exists {
        return KernelBinary::LocallyCompiled(local);
    }
    if !adaptive && have_precompiled {
        // Precompiled set exists but not for this architecture.
        return KernelBinary::Unavailable;
    }
    if !nvcc_found || nvcc_version < 101 {
        return KernelBinary::Unavailable;
    }
    KernelBinary::NeedsCompile(local)
}

/// Kernel module load gating.
pub fn load_kernels_decision(
    module_loaded: bool,
    adaptive: bool,
    context_set: bool,
    device_supported: bool,
    cubin_found: bool,
    module_load_ok: bool,
) -> bool {
    if module_loaded && !adaptive {
        return true;
    }
    if !context_set || !device_supported || !cubin_found {
        return false;
    }
    module_load_ok
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryType {
    Global,
    ImageTexture,
    DeviceOnly,
    ReadWrite,
    Host,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemAction {
    GenericAlloc,
    GlobalAlloc,
    GlobalFreeThenAlloc,
    ImageAlloc,
    ImageFreeThenAlloc,
    CopyToResident,
    MoveToHost,
    CopyFromDevice,
    ZeroDevice,
    FreeGeneric,
    Unsupported,
    NoOp,
}

/// Memory-type dispatch for alloc/copy/move/zero/free.
pub fn mem_dispatch(
    operation: &str,
    memory_type: MemoryType,
    device_pointer_set: bool,
    resident: bool,
    shared_aliases_host: bool,
) -> MemAction {
    match operation {
        "alloc" => match memory_type {
            MemoryType::ImageTexture | MemoryType::Global => MemAction::Unsupported,
            _ => MemAction::GenericAlloc,
        },
        "copy_to" => match memory_type {
            MemoryType::Global => {
                if resident { MemAction::CopyToResident } else { MemAction::GlobalFreeThenAlloc }
            }
            MemoryType::ImageTexture => {
                if device_pointer_set { MemAction::CopyToResident } else { MemAction::ImageAlloc }
            }
            _ => {
                if device_pointer_set { MemAction::CopyToResident } else { MemAction::GenericAlloc }
            }
        },
        "move_to_host" => match memory_type {
            MemoryType::Global | MemoryType::ImageTexture => MemAction::MoveToHost,
            _ => MemAction::NoOp,
        },
        "copy_from" => {
            if memory_type == MemoryType::ImageTexture || shared_aliases_host {
                MemAction::NoOp
            } else {
                MemAction::CopyFromDevice
            }
        }
        "zero" => {
            if shared_aliases_host {
                MemAction::NoOp
            } else {
                MemAction::ZeroDevice
            }
        }
        "free" => MemAction::FreeGeneric,
        _ => MemAction::NoOp,
    }
}

/// Integrated GPUs force frequently-copied read/write allocations
/// into shared memory.
pub fn force_shared_alloc(integrated_gpu: bool, memory_type: MemoryType, host_pointer_set: bool) -> bool {
    integrated_gpu && memory_type == MemoryType::ReadWrite && host_pointer_set
}

/// Shared allocation strategy: page-aligned host memory registered
/// with CUDA, falling back to CUDA host allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedAllocStrategy {
    RegisteredHostMemory,
    CudaHostAlloc,
    Failed,
}

pub fn shared_alloc_strategy(
    page_aligned_alloc_ok: bool,
    register_ok: bool,
    cuda_host_alloc_ok: bool,
) -> SharedAllocStrategy {
    if page_aligned_alloc_ok && register_ok {
        SharedAllocStrategy::RegisteredHostMemory
    } else if cuda_host_alloc_ok {
        SharedAllocStrategy::CudaHostAlloc
    } else {
        SharedAllocStrategy::Failed
    }
}

/// Texture source pitch: row bytes rounded up to pitch alignment.
pub fn tex_src_pitch(width: usize, elem_size: usize, pitch_alignment: usize) -> usize {
    let row = width * elem_size;
    if pitch_alignment == 0 {
        row
    } else {
        row.div_ceil(pitch_alignment) * pitch_alignment
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexCopyParams {
    pub src_pitch: usize,
    pub dst_pitch: usize,
    pub width_bytes: usize,
    pub height: usize,
}

pub fn tex_2d_copy_param(
    width: usize,
    height: usize,
    elem_size: usize,
    pitch_alignment: usize,
) -> TexCopyParams {
    let pitch = tex_src_pitch(width, elem_size, pitch_alignment);
    TexCopyParams {
        src_pitch: pitch,
        dst_pitch: pitch,
        width_bytes: width * elem_size,
        height,
    }
}

/// Graphics interop is used when the display device matches this GPU
/// (same PCI location) and interop is compiled in.
pub fn should_use_graphics_interop(
    interop_compiled: bool,
    same_pci_location: bool,
    display_device_matches: bool,
) -> bool {
    interop_compiled && same_pci_location && display_device_matches
}

/// Attribute query with a default when the driver call fails.
pub fn get_device_default_attribute(query_ok: bool, value: i32, default_value: i32) -> i32 {
    if query_ok { value } else { default_value }
}

/// First error also flips the first-error flag (extra diagnostics).
#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceState {
    pub error_msg: String,
    pub first_error: bool,
    pub scene_max_shaders: i32,
    pub const_copies: Vec<String>,
}

impl Default for CudaDeviceState {
    fn default() -> Self {
        Self {
            error_msg: String::new(),
            first_error: true,
            scene_max_shaders: 0,
            const_copies: Vec::new(),
        }
    }
}

impl CudaDeviceState {
    pub fn set_error(&mut self, error: &str) -> bool {
        let was_first = self.first_error;
        if self.error_msg.is_empty() {
            self.error_msg = error.to_string();
        }
        self.first_error = false;
        was_first
    }
    /// Const copy of the scene data also records max shader count for
    /// sort-kernel shared memory sizing.
    pub fn const_copy_to(&mut self, name: &str, max_shaders: Option<i32>) {
        if name == "data" {
            if let Some(max_shaders) = max_shaders {
                self.scene_max_shaders = max_shaders;
            }
        }
        self.const_copies.push(name.to_string());
    }
    pub fn mem_alloc_sub_ptr(&self, offset_elements: usize, elem_size: usize) -> usize {
        offset_elements * elem_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn support_and_peer_gates() {
        assert!(!support_device(3));
        assert!(support_device(5));
        assert!(check_peer_access(false, PeerKind::Cuda, true, true, true, true));
        assert!(!check_peer_access(true, PeerKind::Cuda, true, true, true, true));
        assert!(!check_peer_access(false, PeerKind::Other, true, true, true, true));
        assert!(!check_peer_access(false, PeerKind::Optix, true, false, true, true));
    }
    #[test]
    fn kernel_binary_selection() {
        let cubin = compile_kernel_decision(
            "kernel", false, 8, 6, false, true, false, false, true, false, 0, "abc",
        );
        assert!(matches!(cubin, KernelBinary::PrecompiledCubin(_)));
        let local = compile_kernel_decision(
            "kernel", false, 8, 6, true, true, false, true, true, false, 0, "abc",
        );
        assert_eq!(
            local,
            KernelBinary::LocallyCompiled("cycles_kernel_sm_86_abc.cubin".to_string())
        );
        let unavailable = compile_kernel_decision(
            "kernel", false, 8, 6, false, false, false, false, true, true, 120, "abc",
        );
        assert_eq!(unavailable, KernelBinary::Unavailable);
        let compile = compile_kernel_decision(
            "kernel", true, 9, 0, true, false, false, false, false, true, 120, "abc",
        );
        assert!(matches!(compile, KernelBinary::NeedsCompile(_)));
    }
    #[test]
    fn flags_dispatch_and_pitch() {
        let flags = compile_kernel_get_common_cflags(8, 6, "/inc", true, 7, Some("-O3"), true, false);
        assert!(flags.contains("-arch=sm_86"));
        assert!(flags.contains("-D__KERNEL_FEATURES__=7"));
        assert!(flags.contains("-DWITH_NANOVDB"));
        assert_eq!(
            mem_dispatch("alloc", MemoryType::Global, false, false, false),
            MemAction::Unsupported
        );
        assert_eq!(
            mem_dispatch("copy_from", MemoryType::Host, true, true, true),
            MemAction::NoOp
        );
        assert_eq!(tex_src_pitch(100, 4, 128), 512);
        assert!(load_kernels_decision(true, false, false, false, false, false));
        assert!(!load_kernels_decision(false, false, true, true, false, true));
    }
}
