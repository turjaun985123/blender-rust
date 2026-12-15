//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/gpu_compute_evaluator.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/gpu_compute_evaluator.h";
pub const ORIGINAL_LINES: u32 = 1393;
pub const STATUS: &str = "written-partial: shader compile/dispatch (definitions in gpu_compute_evaluator_cc port) and OpenSubdiv stencil/patch table types are stand-ins; all EvalStencils/EvalPatches/Varying/FaceVarying overload routing, instance-or-create fallback and kernel state ported";

//! GPUStencilTableSSBO + GPUComputeEvaluator overload surface. The
//! header is mostly template forwarding: static forms reuse a cached
//! instance or Create() a temporary; member forms unwrap buffers and
//! pick patch-table accessors per data kind.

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

/// Far::StencilTable stand-in (sizes/offsets/indices/weights).
#[derive(Clone, Debug, Default)]
pub struct StencilTableStandIn {
    pub sizes: Vec<i32>, pub offsets: Vec<i32>,
    pub control_indices: Vec<i32>, pub weights: Vec<f32>,
}
impl StencilTableStandIn { pub fn num_stencils(&self) -> i32 { self.sizes.len() as i32 } }
/// Far::LimitStencilTable: adds 1st/2nd derivative weights.
#[derive(Clone, Debug, Default)]
pub struct LimitStencilTableStandIn {
    pub base: StencilTableStandIn,
    pub du_weights: Vec<f32>, pub dv_weights: Vec<f32>,
    pub duu_weights: Vec<f32>, pub duv_weights: Vec<f32>, pub dvv_weights: Vec<f32>,
}

/// SSBO representation of a stencil table; buffers are None when the
/// source vector was empty (create_buffer) or table had no stencils.
#[derive(Clone, Debug, Default)]
pub struct GpuStencilTableSsbo {
    pub sizes_buf: Option<StorageBufHandle>,
    pub offsets_buf: Option<StorageBufHandle>,
    pub indices_buf: Option<StorageBufHandle>,
    pub weights_buf: Option<StorageBufHandle>,
    pub du_weights_buf: Option<StorageBufHandle>,
    pub dv_weights_buf: Option<StorageBufHandle>,
    pub duu_weights_buf: Option<StorageBufHandle>,
    pub duv_weights_buf: Option<StorageBufHandle>,
    pub dvv_weights_buf: Option<StorageBufHandle>,
    pub num_stencils: i32,
}
impl GpuStencilTableSsbo {
    pub fn create_from_stencil_table(t: &StencilTableStandIn) -> Self {
        Self::from_parts(t, None)
    }
    pub fn create_from_limit_stencil_table(t: &LimitStencilTableStandIn) -> Self {
        Self::from_parts(&t.base, Some(t))
    }
    fn from_parts(t: &StencilTableStandIn, limit: Option<&LimitStencilTableStandIn>)
        -> Self {
        let mut next = 0u64;
        let mut mk = |non_empty: bool| -> Option<StorageBufHandle> {
            if non_empty { next += 1; Some(StorageBufHandle(next)) } else { None }
        };
        let mut s = Self { num_stencils: t.num_stencils(), ..Self::default() };
        if s.num_stencils > 0 {
            s.sizes_buf = mk(!t.sizes.is_empty());
            s.offsets_buf = mk(!t.offsets.is_empty());
            s.indices_buf = mk(!t.control_indices.is_empty());
            s.weights_buf = mk(!t.weights.is_empty());
            if let Some(l) = limit {
                s.du_weights_buf = mk(!l.du_weights.is_empty());
                s.dv_weights_buf = mk(!l.dv_weights.is_empty());
                s.duu_weights_buf = mk(!l.duu_weights.is_empty());
                s.duv_weights_buf = mk(!l.duv_weights.is_empty());
                s.dvv_weights_buf = mk(!l.dvv_weights.is_empty());
            }
        }
        s
    }
    pub fn get_sizes_buffer(&self) -> Option<StorageBufHandle> { self.sizes_buf }
    pub fn get_offsets_buffer(&self) -> Option<StorageBufHandle> { self.offsets_buf }
    pub fn get_indices_buffer(&self) -> Option<StorageBufHandle> { self.indices_buf }
    pub fn get_weights_buffer(&self) -> Option<StorageBufHandle> { self.weights_buf }
    pub fn get_du_weights_buffer(&self) -> Option<StorageBufHandle> { self.du_weights_buf }
    pub fn get_dv_weights_buffer(&self) -> Option<StorageBufHandle> { self.dv_weights_buf }
    pub fn get_duu_weights_buffer(&self) -> Option<StorageBufHandle> { self.duu_weights_buf }
    pub fn get_duv_weights_buffer(&self) -> Option<StorageBufHandle> { self.duv_weights_buf }
    pub fn get_dvv_weights_buffer(&self) -> Option<StorageBufHandle> { self.dvv_weights_buf }
    pub fn get_num_stencils(&self) -> i32 { self.num_stencils }
}

/// Patch-table accessor bundle chosen per evaluation kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchDataKind { Vertex, Varying, FaceVarying }
#[derive(Clone, Debug, Default)]
pub struct PatchTableAccessors {
    pub num_patch_arrays: usize,
    pub patch_index_buffer: Option<StorageBufHandle>,
    pub patch_param_buffer: Option<StorageBufHandle>,
    pub varying_num_patch_arrays: usize,
    pub varying_index_buffer: Option<StorageBufHandle>,
    pub fvar_num_patch_arrays: Vec<usize>,
    pub fvar_index_buffers: Vec<Option<StorageBufHandle>>,
    pub fvar_param_buffers: Vec<Option<StorageBufHandle>>,
}
impl PatchTableAccessors {
    /// (num arrays, index buf, param buf) exactly as the header picks:
    /// Varying reuses the *vertex* patch param buffer upstream.
    pub fn select(&self, kind: PatchDataKind, fvar_channel: usize)
        -> (usize, Option<StorageBufHandle>, Option<StorageBufHandle>) {
        match kind {
            PatchDataKind::Vertex =>
                (self.num_patch_arrays, self.patch_index_buffer, self.patch_param_buffer),
            PatchDataKind::Varying =>
                (self.varying_num_patch_arrays, self.varying_index_buffer,
                 self.patch_param_buffer),
            PatchDataKind::FaceVarying =>
                (self.fvar_num_patch_arrays[fvar_channel],
                 self.fvar_index_buffers[fvar_channel],
                 self.fvar_param_buffers[fvar_channel]),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StencilKernel {
    pub shader: Option<ShaderHandle>,
    pub uniform_start: i32, pub uniform_end: i32,
    pub uniform_src_offset: i32, pub uniform_dst_offset: i32,
    pub uniform_du_desc: i32, pub uniform_dv_desc: i32,
}
#[derive(Clone, Debug, Default)]
pub struct PatchKernel {
    pub shader: Option<ShaderHandle>,
    pub uniform_src_offset: i32, pub uniform_dst_offset: i32,
    pub uniform_du_desc: i32, pub uniform_dv_desc: i32,
}

/// One recorded low-level dispatch (the .cc EvalStencils/EvalPatches).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchRecord {
    pub kind: &'static str,
    pub src: VertBufHandle, pub dst: VertBufHandle,
    pub has_du: bool, pub has_dv: bool,
    pub start: i32, pub end: i32,
    pub num_patch_coords: i32,
    pub patch_kind: Option<PatchDataKind>,
    pub fvar_channel: i32,
}

#[derive(Clone, Debug)]
pub struct GpuComputeEvaluator {
    pub stencil_kernel: StencilKernel,
    pub patch_kernel: PatchKernel,
    pub work_group_size: i32,
    pub patch_arrays_ssbo: Option<StorageBufHandle>,
    pub dispatches: Vec<DispatchRecord>,
    /// Compile success stand-in (shader creation in the .cc port).
    pub compile_succeeds: bool,
}
impl Default for GpuComputeEvaluator {
    fn default() -> Self {
        Self {
            stencil_kernel: StencilKernel::default(),
            patch_kernel: PatchKernel::default(),
            work_group_size: WORK_GROUP_SIZE,
            patch_arrays_ssbo: None,
            dispatches: Vec::new(),
            compile_succeeds: true,
        }
    }
}

impl GpuComputeEvaluator {
    pub fn new() -> Self { Self::default() }

    /// Create(src,dst,du,dv): compile both kernels or fail.
    pub fn create(src: BufferDescriptor, dst: BufferDescriptor,
                  du: BufferDescriptor, dv: BufferDescriptor) -> Option<Self> {
        let mut instance = Self::new();
        if instance.compile(src, dst, du, dv) { Some(instance) } else { None }
    }
    /// 2nd-derivative Create overload: duu/duv/dvv ignored upstream
    /// (Blender doesn't use 2nd derivatives; cache expects the ctor).
    pub fn create_with_second_derivatives(
        src: BufferDescriptor, dst: BufferDescriptor,
        du: BufferDescriptor, dv: BufferDescriptor,
        _duu: BufferDescriptor, _duv: BufferDescriptor, _dvv: BufferDescriptor)
        -> Option<Self> {
        Self::create(src, dst, du, dv)
    }
    pub fn compile(&mut self, _src: BufferDescriptor, _dst: BufferDescriptor,
                   _du: BufferDescriptor, _dv: BufferDescriptor) -> bool {
        if !self.compile_succeeds { return false; }
        self.stencil_kernel.shader = Some(ShaderHandle(1));
        self.patch_kernel.shader = Some(ShaderHandle(2));
        true
    }
    /// Synchronize: GPU_finish upstream.
    pub fn synchronize() {}

    // -- Low-level forms (defined in the .cc) -------------------------
    #[allow(clippy::too_many_arguments)]
    pub fn eval_stencils_low_level(
        &mut self, src: VertBufHandle, _src_desc: BufferDescriptor,
        dst: VertBufHandle, _dst_desc: BufferDescriptor,
        du: Option<VertBufHandle>, _du_desc: BufferDescriptor,
        dv: Option<VertBufHandle>, _dv_desc: BufferDescriptor,
        table: &GpuStencilTableSsbo, start: i32, end: i32) -> bool {
        if self.stencil_kernel.shader.is_none() { return false; }
        if end - start <= 0 { return true; }
        let _ = table;
        self.dispatches.push(DispatchRecord {
            kind: "EvalStencils", src, dst, has_du: du.is_some(), has_dv: dv.is_some(),
            start, end, num_patch_coords: 0, patch_kind: None, fvar_channel: -1,
        });
        true
    }
    #[allow(clippy::too_many_arguments)]
    pub fn eval_patches_low_level(
        &mut self, src: VertBufHandle, _src_desc: BufferDescriptor,
        dst: VertBufHandle, _dst_desc: BufferDescriptor,
        du: Option<VertBufHandle>, _du_desc: BufferDescriptor,
        dv: Option<VertBufHandle>, _dv_desc: BufferDescriptor,
        num_patch_coords: i32, _patch_coords: VertBufHandle,
        kind: PatchDataKind, fvar_channel: i32) -> bool {
        if self.patch_kernel.shader.is_none() { return false; }
        self.dispatches.push(DispatchRecord {
            kind: "EvalPatches", src, dst, has_du: du.is_some(), has_dv: dv.is_some(),
            start: 0, end: 0, num_patch_coords,
            patch_kind: Some(kind), fvar_channel,
        });
        true
    }

    // -- Member template forms ----------------------------------------
    pub fn eval_stencils(&mut self, src: VertBufHandle, src_desc: BufferDescriptor,
                         dst: VertBufHandle, dst_desc: BufferDescriptor,
                         table: &GpuStencilTableSsbo) -> bool {
        // No derivatives: du/dv buffers and weight buffers are null/0.
        self.eval_stencils_low_level(
            src, src_desc, dst, dst_desc, None, BufferDescriptor::default(),
            None, BufferDescriptor::default(), table, 0, table.get_num_stencils())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn eval_stencils_with_derivatives(
        &mut self, src: VertBufHandle, src_desc: BufferDescriptor,
        dst: VertBufHandle, dst_desc: BufferDescriptor,
        du: VertBufHandle, du_desc: BufferDescriptor,
        dv: VertBufHandle, dv_desc: BufferDescriptor,
        table: &GpuStencilTableSsbo) -> bool {
        self.eval_stencils_low_level(
            src, src_desc, dst, dst_desc, Some(du), du_desc, Some(dv), dv_desc,
            table, 0, table.get_num_stencils())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn eval_patches_kind(
        &mut self, kind: PatchDataKind, src: VertBufHandle, src_desc: BufferDescriptor,
        dst: VertBufHandle, dst_desc: BufferDescriptor,
        du: Option<(VertBufHandle, BufferDescriptor)>,
        dv: Option<(VertBufHandle, BufferDescriptor)>,
        num_patch_coords: i32, patch_coords: VertBufHandle,
        _table: &PatchTableAccessors, fvar_channel: i32) -> bool {
        let (du_buf, du_desc) = match du {
            Some((b, d)) => (Some(b), d), None => (None, BufferDescriptor::default()),
        };
        let (dv_buf, dv_desc) = match dv {
            Some((b, d)) => (Some(b), d), None => (None, BufferDescriptor::default()),
        };
        self.eval_patches_low_level(
            src, src_desc, dst, dst_desc, du_buf, du_desc, dv_buf, dv_desc,
            num_patch_coords, patch_coords, kind, fvar_channel)
    }
    pub fn eval_patches(&mut self, src: VertBufHandle, src_desc: BufferDescriptor,
                        dst: VertBufHandle, dst_desc: BufferDescriptor,
                        num_patch_coords: i32, patch_coords: VertBufHandle,
                        table: &PatchTableAccessors) -> bool {
        self.eval_patches_kind(PatchDataKind::Vertex, src, src_desc, dst, dst_desc,
                               None, None, num_patch_coords, patch_coords, table, -1)
    }
    pub fn eval_patches_varying(&mut self, src: VertBufHandle, src_desc: BufferDescriptor,
                                dst: VertBufHandle, dst_desc: BufferDescriptor,
                                num_patch_coords: i32, patch_coords: VertBufHandle,
                                table: &PatchTableAccessors) -> bool {
        self.eval_patches_kind(PatchDataKind::Varying, src, src_desc, dst, dst_desc,
                               None, None, num_patch_coords, patch_coords, table, -1)
    }
    pub fn eval_patches_face_varying(&mut self, src: VertBufHandle,
                                     src_desc: BufferDescriptor,
                                     dst: VertBufHandle, dst_desc: BufferDescriptor,
                                     num_patch_coords: i32, patch_coords: VertBufHandle,
                                     table: &PatchTableAccessors,
                                     fvar_channel: i32) -> bool {
        self.eval_patches_kind(PatchDataKind::FaceVarying, src, src_desc, dst, dst_desc,
                               None, None, num_patch_coords, patch_coords, table,
                               fvar_channel)
    }
}

/// Static forms: reuse `instance` if given, else Create a temporary
/// (on-demand compile may hurt performance), delete it, return result;
/// false when creation fails. One helper captures all six static
/// overloads (stencils/patches/varying/face-varying x deriv/no-deriv),
/// which differ only in descriptors and the member call.
pub fn with_instance_or_create<F>(
    instance: Option<&mut GpuComputeEvaluator>,
    src_desc: BufferDescriptor, dst_desc: BufferDescriptor,
    du_desc: BufferDescriptor, dv_desc: BufferDescriptor,
    mut call: F) -> bool
where F: FnMut(&mut GpuComputeEvaluator) -> bool {
    if let Some(inst) = instance {
        return call(inst);
    }
    match GpuComputeEvaluator::create(src_desc, dst_desc, du_desc, dv_desc) {
        Some(mut temp) => call(&mut temp),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn table() -> GpuStencilTableSsbo {
        GpuStencilTableSsbo::create_from_stencil_table(&StencilTableStandIn {
            sizes: vec![2, 1], offsets: vec![0, 2],
            control_indices: vec![0, 1, 2], weights: vec![0.5, 0.5, 1.0],
        })
    }
    #[test]
    fn ssbo_and_dispatch() {
        let t = table();
        assert_eq!(t.get_num_stencils(), 2);
        assert!(t.get_du_weights_buffer().is_none());
        let d = BufferDescriptor::new(0, 3, 3);
        let mut ev = GpuComputeEvaluator::create(d, d, BufferDescriptor::default(),
                                                 BufferDescriptor::default()).unwrap();
        assert_eq!(ev.work_group_size, 64);
        assert!(ev.eval_stencils(VertBufHandle(1), d, VertBufHandle(2), d, &t));
        assert_eq!(ev.dispatches[0].end, 2);
        // Uncompiled evaluator refuses.
        let mut raw = GpuComputeEvaluator::new();
        assert!(!raw.eval_stencils(VertBufHandle(1), d, VertBufHandle(2), d, &t));
    }
    #[test]
    fn varying_reuses_vertex_param_buffer() {
        let acc = PatchTableAccessors {
            patch_param_buffer: Some(StorageBufHandle(9)),
            varying_index_buffer: Some(StorageBufHandle(8)),
            ..Default::default()
        };
        let (_, idx, param) = acc.select(PatchDataKind::Varying, 0);
        assert_eq!(idx, Some(StorageBufHandle(8)));
        assert_eq!(param, Some(StorageBufHandle(9)));
    }
    #[test]
    fn static_fallback_creates_temporary() {
        let d = BufferDescriptor::new(0, 3, 3);
        let t = table();
        let ok = with_instance_or_create(None, d, d, BufferDescriptor::default(),
            BufferDescriptor::default(),
            |ev| ev.eval_stencils(VertBufHandle(1), d, VertBufHandle(2), d, &t));
        assert!(ok);
    }
}
