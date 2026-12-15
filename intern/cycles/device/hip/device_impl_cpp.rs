//! Rust port of `intern/cycles/device/hip/device_impl.cpp`: the HIP
//! device implementation — context setup decisions, kernel compilation
//! flag/path construction, module loading, memory allocation/copy
//! accounting, image texture descriptors, and peer/interop gating.
//! Native HIP calls are recorded as backend actions over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/device_impl.cpp";
pub const ORIGINAL_LINES: u32 = 1019;
pub const STATUS: &str = "written-partial: HIP runtime/context/module calls, hipcc subprocess compilation, texture-object creation and mapped-host-memory mechanics omitted; support/peer/interop gating, compile flag and fatbin path construction, load decisions, allocation/copy accounting and image pitch logic modelled over stand-ins";

use std::collections::HashMap;

pub const BVH_LAYOUT_BVH2: u32 = 1 << 1;
/// Kernel-feature bit that switches local-memory reservation to the
/// raytrace shading kernel.
pub const KERNEL_FEATURE_NODE_RAYTRACE: u64 = 1 << 0;
pub const GPU_RENDERING_DOCS: &str =
    "https://docs.blender.org/manual/en/latest/render/cycles/gpu_rendering.html";

/// Precompiled kernels ship as fatbins under the library path; their
/// presence is just that directory existing.
pub fn have_precompiled_kernels(lib_path_exists: bool) -> bool {
    lib_path_exists
}

pub fn get_bvh_layout_mask(_kernel_features: u64) -> u32 {
    BVH_LAYOUT_BVH2
}

/// Context creation flags: always resize local memory to max (so the
/// reservation is predictable); map host memory when supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextFlags {
    pub lmem_resize_to_max: bool,
    pub map_host: bool,
}

pub fn context_flags(can_map_host: bool) -> ContextFlags {
    ContextFlags { lmem_resize_to_max: true, map_host: can_map_host }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerDeviceType {
    Hip,
    Optix,
    Other,
}

/// Peer access requires a different HIP/OptiX device, basic peer
/// access, and array access over the link; enabling happens in both
/// directions.
pub fn check_peer_access(
    same_device: bool,
    peer_type: PeerDeviceType,
    can_access_peer: bool,
    array_access_supported: bool,
) -> bool {
    if same_device || peer_type == PeerDeviceType::Other {
        return false;
    }
    can_access_peer && array_access_supported
}

/// Common hipcc flags: C++17, machine word size, HIPCC define, source
/// include path, optional adaptive-compilation feature define, extra
/// flags from the environment, and build-option defines.
pub fn compile_kernel_get_common_cflags(
    machine_bits: u32,
    include_path: &str,
    adaptive_compilation: bool,
    kernel_features: u64,
    extra_cflags: Option<&str>,
    with_nanovdb: bool,
    with_cycles_debug: bool,
) -> String {
    let mut cflags = format!("-std=c++17 -m{machine_bits} -DHIPCC -I\"{include_path}\"");
    if adaptive_compilation {
        cflags += &format!(" -D__KERNEL_FEATURES__={kernel_features}");
    }
    if let Some(extra) = extra_cflags {
        cflags += " ";
        cflags += extra;
    }
    if with_nanovdb {
        cflags += " -DWITH_NANOVDB";
    }
    if with_cycles_debug {
        cflags += " -DWITH_CYCLES_DEBUG";
    }
    cflags
}

/// Precompiled fatbin path for a kernel name and architecture.
pub fn precompiled_fatbin_path(name: &str, arch: &str) -> String {
    format!("lib/{name}_{arch}.fatbin.zst")
}

/// Where a kernel binary comes from, in preference order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelSource {
    Precompiled(String),
    CachedLocal(String),
    Compile { command: String, output: String },
    UnsupportedDevice,
}

/// Decide the kernel source: precompiled fatbin (unless adaptive
/// compilation), then a locally cached compile keyed by source hash,
/// then a fresh hipcc invocation. Unsupported devices get nothing.
#[allow(clippy::too_many_arguments)]
pub fn compile_kernel_plan(
    adaptive_compilation: bool,
    precompiled_exists: bool,
    cached_exists: bool,
    supported: bool,
    name: &str,
    arch: &str,
    compiler_path: &str,
    common_cflags: &str,
    source_path: &str,
    base: &str,
    cache_dir: &str,
    source_md5: &str,
) -> KernelSource {
    if !adaptive_compilation && precompiled_exists {
        return KernelSource::Precompiled(precompiled_fatbin_path(name, arch));
    }
    if !supported {
        return KernelSource::UnsupportedDevice;
    }
    let output = format!("{cache_dir}/{name}_{arch}_{source_md5}.fatbin");
    if cached_exists {
        return KernelSource::CachedLocal(output);
    }
    let command = format!(
        "{compiler_path} {common_cflags} -I \"{source_path}\" --{base} \"{source_path}/kernel/device/hip/kernel.cpp\" -o \"{output}\""
    );
    KernelSource::Compile { command, output }
}

/// Load decision: an already-loaded module is kept (reload under
/// adaptive compilation is unsupported), a missing context or an
/// unsupported device fails, an empty fatbin path fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadDecision {
    AlreadyLoaded,
    NoContext,
    Unsupported,
    NoFatbin,
    Load,
}

pub fn load_kernels_decision(
    module_loaded: bool,
    has_context: bool,
    supported: bool,
    fatbin_empty: bool,
) -> LoadDecision {
    if module_loaded {
        LoadDecision::AlreadyLoaded
    } else if !has_context {
        LoadDecision::NoContext
    } else if !supported {
        LoadDecision::Unsupported
    } else if fatbin_empty {
        LoadDecision::NoFatbin
    } else {
        LoadDecision::Load
    }
}

/// Kernel launched once to reserve local memory: the raytrace shading
/// kernel when node raytracing is in the feature set, else plain
/// surface shading.
pub fn reserve_local_memory_kernel(kernel_features: u64) -> &'static str {
    if kernel_features & KERNEL_FEATURE_NODE_RAYTRACE != 0 {
        "integrator_shade_surface_raytrace"
    } else {
        "integrator_shade_surface"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    ReadOnly,
    ReadWrite,
    DeviceOnly,
    Global,
    ImageTexture,
}

/// Allocation accounting over stand-in device pointers.
#[derive(Clone, Debug, Default)]
pub struct HipDevice {
    pub hip_dev_id: i32,
    pub hip_dev_architecture: i32,
    pub pitch_alignment: i32,
    pub can_map_host: bool,
    pub first_error: bool,
    pub error: Option<String>,
    pub allocations: HashMap<u64, usize>,
    pub shared_allocations: HashMap<u64, usize>,
    pub actions: Vec<String>,
    next_pointer: u64,
}

impl HipDevice {
    pub fn new(hip_dev_id: i32, major: i32, minor: i32, pitch_alignment: i32) -> Self {
        Self {
            hip_dev_id,
            hip_dev_architecture: major * 100 + minor * 10,
            pitch_alignment,
            first_error: true,
            next_pointer: 0x1000,
            ..Self::default()
        }
    }

    /// Store the error; the first one also carries the documentation
    /// hint. Returns the full message recorded.
    pub fn set_error(&mut self, error: &str) -> String {
        let message = if self.first_error {
            self.first_error = false;
            format!("{error}\nRefer to the Cycles GPU rendering documentation: {GPU_RENDERING_DOCS}")
        } else {
            error.to_string()
        };
        self.error = Some(message.clone());
        message
    }

    /// Navi/RDNA and up only; older parts get a named error.
    pub fn support_device(&mut self, major: i32, device_name: &str) -> bool {
        if major >= 10 {
            return true;
        }
        self.set_error(&format!(
            "HIP backend requires AMD RDNA graphics card or up, but found {device_name}."
        ));
        false
    }

    fn alloc_pointer(&mut self, size: usize, shared: bool) -> u64 {
        let pointer = self.next_pointer;
        self.next_pointer += 0x1000;
        if shared {
            self.shared_allocations.insert(pointer, size);
        } else {
            self.allocations.insert(pointer, size);
        }
        pointer
    }

    pub fn alloc_device(&mut self, size: usize) -> Option<u64> {
        self.actions.push(format!("hipMalloc({size})"));
        Some(self.alloc_pointer(size, false))
    }
    pub fn free_device(&mut self, pointer: u64) {
        self.actions.push("hipFree".into());
        self.allocations.remove(&pointer);
    }
    pub fn shared_alloc(&mut self, size: usize) -> Option<u64> {
        self.actions.push(format!("hipHostMalloc({size}, mapped)"));
        Some(self.alloc_pointer(size, true))
    }
    pub fn shared_free(&mut self, pointer: u64, _size: usize) {
        self.actions.push("hipHostFree".into());
        self.shared_allocations.remove(&pointer);
    }
    /// Mapped host memory is its own device pointer in this model.
    pub fn shared_to_device_pointer(&mut self, shared_pointer: u64) -> u64 {
        self.actions.push("hipHostGetDevicePointer".into());
        shared_pointer
    }
    pub fn copy_host_to_device(&mut self, _device_pointer: u64, size: usize) {
        self.actions.push(format!("hipMemcpyHtoD({size})"));
    }

    /// Generic memory operations dispatch by kind: global memory goes
    /// through the module-global path, images through textures.
    pub fn mem_alloc(&mut self, kind: MemoryKind, size: usize) -> u64 {
        match kind {
            MemoryKind::Global => self.global_alloc(size),
            MemoryKind::ImageTexture => self.image_alloc(size),
            _ => self.alloc_device(size).unwrap_or(0),
        }
    }
    pub fn mem_copy_to(&mut self, kind: MemoryKind, size: usize) {
        match kind {
            MemoryKind::Global => self.actions.push(format!("global_copy_to({size})")),
            MemoryKind::ImageTexture => self.actions.push(format!("image_copy_to({size})")),
            _ => self.actions.push(format!("hipMemcpyHtoD({size})")),
        }
    }
    pub fn mem_move_to_host(&mut self, size: usize) {
        self.actions.push(format!("hipMemcpyDtoH({size}); hipFree"));
    }
    /// Partial copy-from: rows `y..y+h` of width `w` elements.
    pub fn mem_copy_from(&mut self, y: usize, w: usize, h: usize, elem: usize) -> usize {
        let bytes = w * h * elem;
        self.actions.push(format!("hipMemcpyDtoH(offset_rows={y}, {bytes})"));
        bytes
    }
    pub fn mem_zero(&mut self, size: usize) {
        self.actions.push(format!("hipMemsetD8(0, {size})"));
    }
    pub fn mem_free(&mut self, kind: MemoryKind, pointer: u64) {
        match kind {
            MemoryKind::Global => self.global_free(pointer),
            MemoryKind::ImageTexture => self.image_free(pointer),
            _ => self.free_device(pointer),
        }
    }
    pub fn mem_alloc_sub_ptr(&self, base_pointer: u64, offset: usize) -> u64 {
        base_pointer + offset as u64
    }

    /// Constant data lands in the `kernel_params` module global at the
    /// named member's offset.
    pub fn const_copy_to(&mut self, name: &str, size: usize) {
        self.actions.push(format!("hipModuleGetGlobal(kernel_params); hipMemcpyHtoD(+offsetof({name}), {size})"));
    }

    pub fn global_alloc(&mut self, size: usize) -> u64 {
        self.actions.push(format!("global_alloc({size})"));
        self.alloc_pointer(size, false)
    }
    pub fn global_free(&mut self, pointer: u64) {
        self.actions.push("global_free".into());
        self.allocations.remove(&pointer);
    }
    pub fn image_alloc(&mut self, size: usize) -> u64 {
        self.actions.push(format!("image_alloc({size})"));
        self.alloc_pointer(size, false)
    }
    pub fn image_free(&mut self, pointer: u64) {
        self.actions.push("hipTexObjectDestroy; hipArrayDestroy".into());
        self.allocations.remove(&pointer);
    }

    pub fn total_allocated(&self) -> usize {
        self.allocations.values().sum::<usize>() + self.shared_allocations.values().sum::<usize>()
    }

    /// Graphics interop is currently never used on HIP: headless has
    /// no graphics context, OpenGL is disabled over a driver bug, and
    /// Vulkan/Metal are unimplemented.
    pub fn should_use_graphics_interop(&self, _headless: bool, _kind: &str) -> bool {
        false
    }

    pub fn get_num_multiprocessors(&self, attribute: Option<i32>) -> i32 {
        attribute.unwrap_or(0)
    }
    pub fn get_max_num_threads_per_multiprocessor(&self, attribute: Option<i32>) -> i32 {
        attribute.unwrap_or(0)
    }
}

/// Source pitch for a texture upload: row bytes rounded up to the
/// device pitch alignment.
pub fn tex_src_pitch(width: usize, element_size: usize, pitch_alignment: usize) -> usize {
    let row = width * element_size;
    if pitch_alignment == 0 {
        return row;
    }
    row.div_ceil(pitch_alignment) * pitch_alignment
}

/// 2D copy parameters for a texture upload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tex2dCopyParam {
    pub src_pitch: usize,
    pub width_bytes: usize,
    pub height: usize,
    pub depth: usize,
}

pub fn tex_2d_copy_param(
    width: usize,
    height: usize,
    depth: usize,
    element_size: usize,
    pitch_alignment: usize,
) -> Tex2dCopyParam {
    Tex2dCopyParam {
        src_pitch: tex_src_pitch(width, element_size, pitch_alignment),
        width_bytes: width * element_size,
        height,
        depth,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gating() {
        assert!(have_precompiled_kernels(true));
        assert_eq!(get_bvh_layout_mask(0), BVH_LAYOUT_BVH2);
        assert!(context_flags(true).map_host);
        assert!(!context_flags(false).map_host);
        assert!(check_peer_access(false, PeerDeviceType::Hip, true, true));
        assert!(!check_peer_access(true, PeerDeviceType::Hip, true, true));
        assert!(!check_peer_access(false, PeerDeviceType::Other, true, true));
        assert!(!check_peer_access(false, PeerDeviceType::Optix, true, false));
    }
    #[test]
    fn compile_plan() {
        let flags = compile_kernel_get_common_cflags(64, "/src", true, 7, Some("-g"), true, false);
        assert!(flags.contains("-m64"));
        assert!(flags.contains("-D__KERNEL_FEATURES__=7"));
        assert!(flags.contains("-DWITH_NANOVDB"));
        assert_eq!(precompiled_fatbin_path("kernel", "gfx1100"), "lib/kernel_gfx1100.fatbin.zst");
        let plan = compile_kernel_plan(
            false, true, false, true, "kernel", "gfx1100", "hipcc", &flags, "/src", "hip",
            "/cache", "abc",
        );
        assert!(matches!(plan, KernelSource::Precompiled(_)));
        let plan = compile_kernel_plan(
            true, true, false, false, "kernel", "gfx900", "hipcc", &flags, "/src", "hip",
            "/cache", "abc",
        );
        assert_eq!(plan, KernelSource::UnsupportedDevice);
        assert_eq!(load_kernels_decision(true, false, false, true), LoadDecision::AlreadyLoaded);
        assert_eq!(load_kernels_decision(false, true, true, false), LoadDecision::Load);
        assert_eq!(reserve_local_memory_kernel(1), "integrator_shade_surface_raytrace");
        assert_eq!(reserve_local_memory_kernel(0), "integrator_shade_surface");
    }
    #[test]
    fn memory_accounting() {
        let mut device = HipDevice::new(0, 11, 0, 256);
        assert_eq!(device.hip_dev_architecture, 1100);
        assert!(device.support_device(11, "RX 7900"));
        assert!(!device.support_device(9, "Vega"));
        assert!(device.error.as_ref().unwrap().contains("RDNA"));
        let p = device.mem_alloc(MemoryKind::ReadWrite, 1024);
        let g = device.mem_alloc(MemoryKind::Global, 512);
        assert_eq!(device.total_allocated(), 1536);
        assert_eq!(device.mem_alloc_sub_ptr(p, 64), p + 64);
        device.mem_free(MemoryKind::ReadWrite, p);
        device.mem_free(MemoryKind::Global, g);
        assert_eq!(device.total_allocated(), 0);
        assert!(!device.should_use_graphics_interop(false, "OPENGL"));
        assert_eq!(tex_src_pitch(100, 4, 256), 512);
        assert_eq!(tex_src_pitch(64, 4, 256), 256);
        assert_eq!(tex_2d_copy_param(100, 50, 1, 4, 256).width_bytes, 400);
    }
}
