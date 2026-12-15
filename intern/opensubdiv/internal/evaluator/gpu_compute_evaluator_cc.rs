//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/gpu_compute_evaluator.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/gpu_compute_evaluator.cc";
pub const ORIGINAL_LINES: u32 = 515;
pub const STATUS: &str = "written-partial: blender::gpu shader creation/dispatch/binding (GPU_shader_*, GPU_compute_dispatch, GPU_memory_barrier, GPU_finish, datatoc shader sources) are stand-in records; slot constants, buffer creation, dispatch-size math, kernel create-info assembly ported";

//! GPU compute evaluator implementation: SSBO creation, dispatch
//! sizing/splitting, stencil/patch kernel binding plans and shader
//! create-info assembly.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferDescriptor { pub offset: i32, pub length: i32, pub stride: i32 }
impl BufferDescriptor {
    pub fn new(offset: i32, length: i32, stride: i32) -> Self {
        Self { offset, length, stride }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageBufHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VertBufHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderHandle(pub u64);

/// Work-group size fixed in the GPUComputeEvaluator constructor.
pub const WORK_GROUP_SIZE: i32 = 64;

// Shader buffer slots (verified).
pub const SHADER_SRC_VERTEX_BUFFER_BUF_SLOT: i32 = 0;
pub const SHADER_DST_VERTEX_BUFFER_BUF_SLOT: i32 = 1;
pub const SHADER_DU_BUFFER_BUF_SLOT: i32 = 2;
pub const SHADER_DV_BUFFER_BUF_SLOT: i32 = 3;
pub const SHADER_SIZES_BUF_SLOT: i32 = 4;
pub const SHADER_OFFSETS_BUF_SLOT: i32 = 5;
pub const SHADER_INDICES_BUF_SLOT: i32 = 6;
pub const SHADER_WEIGHTS_BUF_SLOT: i32 = 7;
pub const SHADER_DU_WEIGHTS_BUF_SLOT: i32 = 8;
pub const SHADER_DV_WEIGHTS_BUF_SLOT: i32 = 9;
pub const SHADER_PATCH_ARRAY_BUFFER_BUF_SLOT: i32 = 4;
pub const SHADER_PATCH_COORDS_BUF_SLOT: i32 = 5;
pub const SHADER_PATCH_INDEX_BUFFER_BUF_SLOT: i32 = 6;
pub const SHADER_PATCH_PARAM_BUFFER_BUF_SLOT: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuUsage { Static, Dynamic }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageBufAlloc {
    pub byte_size: usize, pub usage: GpuUsage,
    pub name: &'static str, pub handle: StorageBufHandle,
}

/// create_buffer: empty source -> nullptr, else static SSBO copy.
pub fn create_buffer<T>(src: &[T], name: &'static str, next_handle: &mut u64)
    -> Option<StorageBufAlloc> {
    if src.is_empty() { return None; }
    *next_handle += 1;
    Some(StorageBufAlloc {
        byte_size: src.len() * std::mem::size_of::<T>(),
        usage: GpuUsage::Static, name, handle: StorageBufHandle(*next_handle),
    })
}

#[derive(Clone, Debug, Default)]
pub struct StencilTableStandIn {
    pub sizes: Vec<i32>, pub offsets: Vec<i32>,
    pub control_indices: Vec<i32>, pub weights: Vec<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct LimitStencilTableStandIn {
    pub base: StencilTableStandIn,
    pub du_weights: Vec<f32>, pub dv_weights: Vec<f32>,
    pub duu_weights: Vec<f32>, pub duv_weights: Vec<f32>, pub dvv_weights: Vec<f32>,
}

/// Buffer names verified: note "osd_sized" (sic) for sizes.
pub const STENCIL_BUFFER_NAMES: &[&str] = &[
    "osd_sized", "osd_offsets", "osd_control_indices", "osd_weights",
    "osd_du_weights", "osd_dv_weights", "osd_duu_weights", "osd_duv_weights",
    "osd_dvv_weights",
];

#[derive(Debug, Default)]
pub struct GpuStencilTableSsbo {
    pub sizes_buf: Option<StorageBufAlloc>,
    pub offsets_buf: Option<StorageBufAlloc>,
    pub indices_buf: Option<StorageBufAlloc>,
    pub weights_buf: Option<StorageBufAlloc>,
    pub du_weights_buf: Option<StorageBufAlloc>,
    pub dv_weights_buf: Option<StorageBufAlloc>,
    pub duu_weights_buf: Option<StorageBufAlloc>,
    pub duv_weights_buf: Option<StorageBufAlloc>,
    pub dvv_weights_buf: Option<StorageBufAlloc>,
    pub num_stencils: i32,
}
impl GpuStencilTableSsbo {
    pub fn from_stencil_table(t: &StencilTableStandIn) -> Self {
        Self::build(t, None)
    }
    pub fn from_limit_stencil_table(t: &LimitStencilTableStandIn) -> Self {
        Self::build(&t.base, Some(t))
    }
    fn build(t: &StencilTableStandIn, limit: Option<&LimitStencilTableStandIn>) -> Self {
        let mut s = Self { num_stencils: t.sizes.len() as i32, ..Self::default() };
        let mut next = 0u64;
        if s.num_stencils > 0 {
            s.sizes_buf = create_buffer(&t.sizes, "osd_sized", &mut next);
            s.offsets_buf = create_buffer(&t.offsets, "osd_offsets", &mut next);
            s.indices_buf = create_buffer(&t.control_indices, "osd_control_indices", &mut next);
            s.weights_buf = create_buffer(&t.weights, "osd_weights", &mut next);
            if let Some(l) = limit {
                s.du_weights_buf = create_buffer(&l.du_weights, "osd_du_weights", &mut next);
                s.dv_weights_buf = create_buffer(&l.dv_weights, "osd_dv_weights", &mut next);
                s.duu_weights_buf = create_buffer(&l.duu_weights, "osd_duu_weights", &mut next);
                s.duv_weights_buf = create_buffer(&l.duv_weights, "osd_duv_weights", &mut next);
                s.dvv_weights_buf = create_buffer(&l.dvv_weights, "osd_dvv_weights", &mut next);
            }
        }
        s
    }
    /// Destructor frees in declaration order; returns freed names.
    pub fn discard_all(&mut self) -> Vec<&'static str> {
        let mut freed = Vec::new();
        for buf in [&mut self.sizes_buf, &mut self.offsets_buf, &mut self.indices_buf,
                    &mut self.weights_buf, &mut self.du_weights_buf, &mut self.dv_weights_buf,
                    &mut self.duu_weights_buf, &mut self.duv_weights_buf,
                    &mut self.dvv_weights_buf] {
            if let Some(b) = buf.take() { freed.push(b.name); }
        }
        freed
    }
}

/// GetDispatchSize: ceil(count / work_group_size).
pub fn get_dispatch_size(count: i32, work_group_size: i32) -> i32 {
    (count + work_group_size - 1) / work_group_size
}

/// DispatchCompute sizing: 1D unless it exceeds max work-group count X,
/// then a near-square 2D split (trimming an empty last row).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchDims { pub x: i32, pub y: i32, pub z: i32 }
pub fn dispatch_dims(total: i32, work_group_size: i32, max_work_group_count_x: i32)
    -> DispatchDims {
    let dispatch_size = get_dispatch_size(total, work_group_size);
    let mut rx = dispatch_size;
    let mut ry = 1;
    if rx > max_work_group_count_x {
        let side = (dispatch_size as f64).sqrt().ceil() as i32;
        rx = side;
        ry = side;
        if rx * (ry - 1) >= dispatch_size { ry -= 1; }
    }
    DispatchDims { x: rx, y: ry, z: 1 }
}
/// Barrier after dispatch: GPU_BARRIER_SHADER_STORAGE.
pub const DISPATCH_BARRIER: &str = "GPU_BARRIER_SHADER_STORAGE";

/// One SSBO binding in a kernel dispatch plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferBinding { pub slot: i32, pub name: &'static str, pub present: bool }

/// EvalStencils binding plan (slots verified above).
pub fn stencil_bindings(has_du: bool, has_dv: bool,
                        has_du_weights: bool, has_dv_weights: bool)
    -> Vec<BufferBinding> {
    let b = |slot, name, present| BufferBinding { slot, name, present };
    vec![
        b(SHADER_SRC_VERTEX_BUFFER_BUF_SLOT, "srcVertexBuffer", true),
        b(SHADER_DST_VERTEX_BUFFER_BUF_SLOT, "dstVertexBuffer", true),
        b(SHADER_DU_BUFFER_BUF_SLOT, "duBuffer", has_du),
        b(SHADER_DV_BUFFER_BUF_SLOT, "dvBuffer", has_dv),
        b(SHADER_SIZES_BUF_SLOT, "sizes_buf", true),
        b(SHADER_OFFSETS_BUF_SLOT, "offsets_buf", true),
        b(SHADER_INDICES_BUF_SLOT, "indices_buf", true),
        b(SHADER_WEIGHTS_BUF_SLOT, "weights_buf", true),
        b(SHADER_DU_WEIGHTS_BUF_SLOT, "du_weights_buf", has_du_weights),
        b(SHADER_DV_WEIGHTS_BUF_SLOT, "dv_weights_buf", has_dv_weights),
    ]
}
/// EvalPatches binding plan.
pub fn patch_bindings(has_du: bool, has_dv: bool) -> Vec<BufferBinding> {
    let b = |slot, name, present| BufferBinding { slot, name, present };
    vec![
        b(SHADER_SRC_VERTEX_BUFFER_BUF_SLOT, "srcVertexBuffer", true),
        b(SHADER_DST_VERTEX_BUFFER_BUF_SLOT, "dstVertexBuffer", true),
        b(SHADER_DU_BUFFER_BUF_SLOT, "duBuffer", has_du),
        b(SHADER_DV_BUFFER_BUF_SLOT, "dvBuffer", has_dv),
        b(SHADER_PATCH_COORDS_BUF_SLOT, "patchCoords", true),
        b(SHADER_PATCH_INDEX_BUFFER_BUF_SLOT, "patchIndexBuffer", true),
        b(SHADER_PATCH_PARAM_BUFFER_BUF_SLOT, "patchParamBuffer", true),
        b(SHADER_PATCH_ARRAY_BUFFER_BUF_SLOT, "patchArrayBuffer", true),
    ]
}

/// Uniform push in EvalStencils/EvalPatches: batchStart/batchEnd (stencil
/// only), srcOffset, dstOffset, and du/dv descriptors as int3 when the
/// cached uniform location is > 0 (TODO upstream about -1 init).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniformPush { pub name: &'static str, pub values: Vec<i32> }
pub fn descriptor_uniform(name: &'static str, location: i32,
                          desc: BufferDescriptor) -> Option<UniformPush> {
    if location > 0 {
        Some(UniformPush { name, values: vec![desc.offset, desc.length, desc.stride] })
    } else { None }
}

/// Shader create-info assembly shared by both kernels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelCreateInfo {
    pub name: &'static str,
    pub local_group_size: (i32, i32, i32),
    pub defines: Vec<(String, String)>,
    pub typedef_sources: Vec<&'static str>,
    pub storage_bufs: Vec<(i32, &'static str, &'static str)>, // slot, qualifier, decl
    pub push_constants: Vec<(&'static str, &'static str)>,    // type, name
    pub builtins: Vec<&'static str>,
    pub compute_source: &'static str,
}

fn base_create_info(name: &'static str, source: &'static str,
                    src: BufferDescriptor, dst: BufferDescriptor,
                    du: BufferDescriptor, dv: BufferDescriptor,
                    work_group_size: i32) -> KernelCreateInfo {
    let mut info = KernelCreateInfo {
        name,
        local_group_size: (work_group_size, 1, 1),
        defines: vec![
            ("LENGTH".into(), src.length.to_string()),
            ("SRC_STRIDE".into(), src.stride.to_string()),
            ("DST_STRIDE".into(), dst.stride.to_string()),
            ("WORK_GROUP_SIZE".into(), work_group_size.to_string()),
        ],
        typedef_sources: vec!["osd_patch_defines.glsl", "osd_patch_basis.glsl"],
        storage_bufs: vec![
            (SHADER_SRC_VERTEX_BUFFER_BUF_SLOT, "read", "float srcVertexBuffer[]"),
            (SHADER_DST_VERTEX_BUFFER_BUF_SLOT, "write", "float dstVertexBuffer[]"),
        ],
        push_constants: vec![("int", "srcOffset"), ("int", "dstOffset")],
        builtins: vec!["GLOBAL_INVOCATION_ID", "NUM_WORK_GROUP"],
        compute_source: source,
    };
    if du.length > 0 || dv.length > 0 {
        info.defines.push(("OPENSUBDIV_GLSL_COMPUTE_USE_1ST_DERIVATIVES".into(), String::new()));
        info.storage_bufs.push((SHADER_DU_BUFFER_BUF_SLOT, "read_write", "float duBuffer[]"));
        info.storage_bufs.push((SHADER_DV_BUFFER_BUF_SLOT, "read_write", "float dvBuffer[]"));
        info.push_constants.push(("int3", "duDesc"));
        info.push_constants.push(("int3", "dvDesc"));
    }
    info
}

pub fn stencil_kernel_create_info(src: BufferDescriptor, dst: BufferDescriptor,
                                  du: BufferDescriptor, dv: BufferDescriptor,
                                  work_group_size: i32) -> KernelCreateInfo {
    let mut info = base_create_info("osd_eval_stencils_comp",
        "osd_eval_stencils_comp.glsl", src, dst, du, dv, work_group_size);
    info.storage_bufs.push((SHADER_SIZES_BUF_SLOT, "read", "int sizes_buf[]"));
    info.storage_bufs.push((SHADER_OFFSETS_BUF_SLOT, "read", "int offsets_buf[]"));
    info.storage_bufs.push((SHADER_INDICES_BUF_SLOT, "read", "int indices_buf[]"));
    info.storage_bufs.push((SHADER_WEIGHTS_BUF_SLOT, "read", "float weights_buf[]"));
    if du.length > 0 || dv.length > 0 {
        info.storage_bufs.push((SHADER_DU_WEIGHTS_BUF_SLOT, "read_write", "float du_weights_buf[]"));
        info.storage_bufs.push((SHADER_DV_WEIGHTS_BUF_SLOT, "read_write", "float dv_weights_buf[]"));
    }
    info.push_constants.push(("int", "batchStart"));
    info.push_constants.push(("int", "batchEnd"));
    info
}

pub fn patch_kernel_create_info(src: BufferDescriptor, dst: BufferDescriptor,
                                du: BufferDescriptor, dv: BufferDescriptor,
                                work_group_size: i32) -> KernelCreateInfo {
    let mut info = base_create_info("osd_eval_patches_comp",
        "osd_eval_patches_comp.glsl", src, dst, du, dv, work_group_size);
    info.builtins.push("NO_BUFFER_TYPE_LINTING");
    info.storage_bufs.push((SHADER_PATCH_ARRAY_BUFFER_BUF_SLOT, "read", "OsdPatchArray patchArrayBuffer[]"));
    info.storage_bufs.push((SHADER_PATCH_COORDS_BUF_SLOT, "read", "OsdPatchCoord patchCoords[]"));
    info.storage_bufs.push((SHADER_PATCH_INDEX_BUFFER_BUF_SLOT, "read", "int patchIndexBuffer[]"));
    info.storage_bufs.push((SHADER_PATCH_PARAM_BUFFER_BUF_SLOT, "read", "OsdPatchParam patchParamBuffer[]"));
    info
}

/// Kernel compile: free old shader, create from info, cache uniform
/// locations; false when creation fails.
#[derive(Clone, Debug, Default)]
pub struct KernelState {
    pub shader: Option<ShaderHandle>,
    pub uniforms: Vec<(&'static str, i32)>,
}
impl KernelState {
    pub fn compile(&mut self, info: &KernelCreateInfo, creation_succeeds: bool,
                   uniform_names: &[&'static str]) -> bool {
        self.shader = None; // GPU_shader_free of the old shader
        if !creation_succeeds { return false; }
        self.shader = Some(ShaderHandle(1));
        self.uniforms = uniform_names.iter().enumerate()
            .map(|(i, n)| (*n, i as i32 + 1)).collect();
        let _ = info;
        true
    }
}
pub const STENCIL_UNIFORM_NAMES: &[&str] =
    &["batchStart", "batchEnd", "srcOffset", "dstOffset", "duDesc", "dvDesc"];
pub const PATCH_UNIFORM_NAMES: &[&str] =
    &["srcOffset", "dstOffset", "duDesc", "dvDesc"];

/// GPUComputeEvaluator::Compile: stencil kernel first, then patch.
pub fn compile_evaluator(src: BufferDescriptor, dst: BufferDescriptor,
                         du: BufferDescriptor, dv: BufferDescriptor,
                         stencil_ok: bool, patch_ok: bool)
    -> Option<(KernelState, KernelState)> {
    let mut stencil = KernelState::default();
    if !stencil.compile(&stencil_kernel_create_info(src, dst, du, dv, WORK_GROUP_SIZE),
                        stencil_ok, STENCIL_UNIFORM_NAMES) {
        return None;
    }
    let mut patch = KernelState::default();
    if !patch.compile(&patch_kernel_create_info(src, dst, du, dv, WORK_GROUP_SIZE),
                      patch_ok, PATCH_UNIFORM_NAMES) {
        return None;
    }
    Some((stencil, patch))
}

/// Patch-arrays SSBO recreated on every EvalPatches call upstream:
/// previous buffer freed, new static "osd_patch_array" allocated.
pub fn patch_arrays_alloc(num_patch_arrays: usize, patch_array_byte_size: usize)
    -> (usize, &'static str, GpuUsage) {
    (num_patch_arrays * patch_array_byte_size, "osd_patch_array", GpuUsage::Static)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_math() {
        assert_eq!(get_dispatch_size(0, 64), 0);
        assert_eq!(get_dispatch_size(65, 64), 2);
        assert_eq!(dispatch_dims(128, 64, 65535), DispatchDims { x: 2, y: 1, z: 1 });
        // 10000 groups > 100 max: sqrt split 100x100.
        let d = dispatch_dims(10000 * 64, 64, 100);
        assert_eq!(d, DispatchDims { x: 100, y: 100, z: 1 });
        // 101 groups: 11x11 -> trimmed to 11x10 (11*10=110 >= 101, 11*9=99 < 101).
        let d = dispatch_dims(101 * 64, 64, 100);
        assert_eq!(d, DispatchDims { x: 11, y: 10, z: 1 });
    }
    #[test]
    fn ssbo_names_and_empty() {
        let mut next = 0;
        assert!(create_buffer::<i32>(&[], "x", &mut next).is_none());
        let t = StencilTableStandIn {
            sizes: vec![1], offsets: vec![0], control_indices: vec![0],
            weights: vec![1.0],
        };
        let mut ssbo = GpuStencilTableSsbo::from_stencil_table(&t);
        assert_eq!(ssbo.sizes_buf.as_ref().unwrap().name, "osd_sized");
        assert!(ssbo.du_weights_buf.is_none());
        assert_eq!(ssbo.discard_all().len(), 4);
    }
    #[test]
    fn create_info_derivatives() {
        let d = BufferDescriptor::new(0, 3, 3);
        let plain = stencil_kernel_create_info(d, d, BufferDescriptor::default(),
                                               BufferDescriptor::default(), 64);
        assert!(!plain.defines.iter().any(|(k, _)| k.contains("DERIVATIVES")));
        let deriv = patch_kernel_create_info(d, d, d, BufferDescriptor::default(), 64);
        assert!(deriv.defines.iter().any(|(k, _)| k.contains("DERIVATIVES")));
        assert!(deriv.builtins.contains(&"NO_BUFFER_TYPE_LINTING"));
        assert_eq!(deriv.local_group_size, (64, 1, 1));
    }
}
