//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/evaluator_impl.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/evaluator_impl.cc";
pub const ORIGINAL_LINES: u32 = 601;
pub const STATUS: &str = "written-partial: OpenSubdiv factories (TopologyRefiner RefineAdaptive/RefineUniform, StencilTableFactory::Create/AppendLocalPoint*, PatchTableFactory::Create) and GPU vertbuf upload in getPatchMap are stand-in plans; StackOrHeapArray, EvalOutputAPI forwarding, strided setters, evaluate* routing and creation option logic ported";

//! Evaluator creation and EvalOutputAPI implementation.

/// StackOrHeapArray<T, N>: small data inline, heap beyond N. Resize
/// never shrinks the allocation (memory traded for performance);
/// growing copies min(old, new) elements.
#[derive(Clone, Debug)]
pub struct StackOrHeapArray<T: Clone + Default, const N: usize> {
    num_elements: usize,
    stack_elements: Vec<T>, // capacity N, allocated lazily as Vec
    heap_elements: Option<Vec<T>>,
    on_heap: bool,
}
impl<T: Clone + Default, const N: usize> Default for StackOrHeapArray<T, N> {
    fn default() -> Self {
        Self { num_elements: 0, stack_elements: Vec::new(),
               heap_elements: None, on_heap: false }
    }
}
impl<T: Clone + Default, const N: usize> StackOrHeapArray<T, N> {
    pub fn new() -> Self { Self::default() }
    pub fn with_size(size: usize) -> Self {
        let mut a = Self::new();
        a.resize(size);
        a
    }
    pub fn size(&self) -> usize { self.num_elements }
    pub fn is_on_heap(&self) -> bool { self.on_heap }
    fn buffer(&self) -> &[T] {
        if self.on_heap { self.heap_elements.as_deref().unwrap_or(&[]) }
        else { &self.stack_elements }
    }
    fn buffer_mut(&mut self) -> &mut Vec<T> {
        if self.on_heap { self.heap_elements.as_mut().unwrap() }
        else { &mut self.stack_elements }
    }
    pub fn data(&self) -> &[T] { &self.buffer()[..self.num_elements] }
    pub fn data_mut(&mut self) -> &mut [T] {
        let n = self.num_elements;
        &mut self.buffer_mut()[..n]
    }
    pub fn resize(&mut self, num_elements: usize) {
        let old = self.num_elements;
        self.num_elements = num_elements;
        if old >= num_elements && (self.on_heap || !self.stack_elements.is_empty()
                                   || num_elements == 0) {
            return; // never re-allocate on shrink/same
        }
        // allocate(): stack when num_elements < N (strict), else heap.
        let want_heap = num_elements >= N;
        if !want_heap && !self.on_heap {
            if self.stack_elements.len() < num_elements {
                self.stack_elements.resize(num_elements, T::default());
            }
            return;
        }
        if want_heap && self.on_heap {
            let heap = self.heap_elements.as_mut().unwrap();
            if heap.len() < num_elements { heap.resize(num_elements, T::default()); }
            return;
        }
        // Moving stack -> heap: copy min(old, new).
        let mut heap = vec![T::default(); num_elements];
        let copy = old.min(num_elements).min(self.stack_elements.len());
        heap[..copy].clone_from_slice(&self.stack_elements[..copy]);
        self.heap_elements = Some(heap);
        self.on_heap = true;
    }
}

/// 32 = inner vertices along a patch at subdivision level 6.
pub const STACK_PATCH_COORDS: usize = 32 * 32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PatchCoord {
    pub array_index: i32, pub patch_index: i32, pub vert_index: i32,
    pub u: f32, pub v: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OpenSubdivPatchCoord { pub ptex_face: i32, pub u: f32, pub v: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchHandle { pub array_index: i32, pub patch_index: i32, pub vert_index: i32 }

/// convertPatchCoordsToArray: FindPatch per coord, PatchCoord(handle,u,v).
/// Upstream dereferences the handle unconditionally.
pub fn convert_patch_coords_to_array<F>(
    patch_coords: &[OpenSubdivPatchCoord],
    find_patch: F,
    array: &mut StackOrHeapArray<PatchCoord, STACK_PATCH_COORDS>)
where F: Fn(i32, f32, f32) -> PatchHandle {
    array.resize(patch_coords.len());
    for (i, c) in patch_coords.iter().enumerate() {
        let h = find_patch(c.ptex_face, c.u, c.v);
        array.data_mut()[i] = PatchCoord {
            array_index: h.array_index, patch_index: h.patch_index,
            vert_index: h.vert_index, u: c.u, v: c.v,
        };
    }
}

/// Recorded implementation calls (EvalOutput stand-in).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImplCall {
    pub kind: &'static str,
    pub channel: i32,
    pub start_vertex: i32,
    pub num_vertices: i32,
    pub num_patch_coords: usize,
    pub first_values: Vec<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct EvalOutputStandIn {
    pub calls: Vec<ImplCall>,
    pub num_vertex_data: i32,
    pub has_vertex_data_flag: bool,
    pub face_varying_source_offset: i32,
}
impl EvalOutputStandIn {
    fn push(&mut self, kind: &'static str, channel: i32, start: i32, num: i32,
            src: &[f32]) {
        self.calls.push(ImplCall {
            kind, channel, start_vertex: start, num_vertices: num,
            num_patch_coords: 0,
            first_values: src.iter().take(3).copied().collect(),
        });
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchMapInfo {
    pub min_patch_face: i32, pub max_patch_face: i32,
    pub max_depth: i32, pub patches_are_triangular: bool,
    pub num_handles: usize, pub num_quadtree_nodes: usize,
}

/// EvalOutputAPI forwarding (patch_map referenced, not owned).
#[derive(Clone, Debug, Default)]
pub struct EvalOutputApi {
    pub implementation: EvalOutputStandIn,
    pub patch_map: PatchMapInfo,
}
impl EvalOutputApi {
    pub fn set_settings(&mut self, num_vertex_data: i32) {
        self.implementation.num_vertex_data = num_vertex_data;
        self.implementation.has_vertex_data_flag = num_vertex_data > 0;
        self.implementation.push("updateSettings", -1, 0, num_vertex_data, &[]);
    }
    pub fn set_coarse_positions(&mut self, pos: &[f32], start: i32, num: i32) {
        self.implementation.push("updateData", -1, start, num, pos);
    }
    pub fn set_varying_data(&mut self, d: &[f32], start: i32, num: i32) {
        self.implementation.push("updateVaryingData", -1, start, num, d);
    }
    pub fn set_vertex_data(&mut self, d: &[f32], start: i32, num: i32) {
        self.implementation.push("updateVertexData", -1, start, num, d);
    }
    pub fn set_face_varying_data(&mut self, ch: i32, d: &[f32], start: i32, num: i32) {
        self.implementation.push("updateFaceVaryingData", ch, start, num, d);
    }
    fn from_buffer(&mut self, kind: &'static str, channel: i32, buffer: &[u8],
                   start_offset: usize, stride: usize, start_vertex: i32, num: i32,
                   components: usize) {
        for i in 0..num {
            let off = start_offset + i as usize * stride;
            let mut values = Vec::new();
            for c in 0..components {
                let o = off + c * 4;
                let mut b = [0u8; 4];
                if o + 4 <= buffer.len() { b.copy_from_slice(&buffer[o..o + 4]); }
                values.push(f32::from_ne_bytes(b));
            }
            self.implementation.push(kind, channel, start_vertex + i, 1, &values);
        }
    }
    pub fn set_coarse_positions_from_buffer(&mut self, buffer: &[u8],
        start_offset: usize, stride: usize, start_vertex: i32, num: i32) {
        self.from_buffer("updateData", -1, buffer, start_offset, stride,
                         start_vertex, num, 3);
    }
    pub fn set_varying_data_from_buffer(&mut self, buffer: &[u8],
        start_offset: usize, stride: usize, start_vertex: i32, num: i32) {
        self.from_buffer("updateVaryingData", -1, buffer, start_offset, stride,
                         start_vertex, num, 3);
    }
    pub fn set_face_varying_data_from_buffer(&mut self, ch: i32, buffer: &[u8],
        start_offset: usize, stride: usize, start_vertex: i32, num: i32) {
        self.from_buffer("updateFaceVaryingData", ch, buffer, start_offset, stride,
                         start_vertex, num, 2);
    }
    pub fn refine(&mut self) {
        self.implementation.push("refine", -1, 0, 0, &[]);
    }
    fn eval_call(&mut self, kind: &'static str, channel: i32, n: usize) {
        self.implementation.calls.push(ImplCall {
            kind, channel, start_vertex: 0, num_vertices: 0,
            num_patch_coords: n, first_values: Vec::new(),
        });
    }
    /// evaluateLimit: derivatives iff either derivative output requested.
    pub fn evaluate_limit(&mut self, ptex_face: i32, u: f32, v: f32,
                          want_dpdu: bool, want_dpdv: bool) {
        assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
        let _ = ptex_face;
        if want_dpdu || want_dpdv {
            self.eval_call("evalPatchesWithDerivatives", -1, 1);
        } else {
            self.eval_call("evalPatches", -1, 1);
        }
    }
    pub fn evaluate_varying(&mut self, _face: i32, u: f32, v: f32) {
        assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
        self.eval_call("evalPatchesVarying", -1, 1);
    }
    pub fn evaluate_vertex_data(&mut self, _face: i32, u: f32, v: f32) {
        assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
        self.eval_call("evalPatchesVertexData", -1, 1);
    }
    pub fn evaluate_face_varying(&mut self, ch: i32, _face: i32, u: f32, v: f32) {
        assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
        self.eval_call("evalPatchesFaceVarying", ch, 1);
    }
    pub fn evaluate_patches_limit(&mut self, coords: &[OpenSubdivPatchCoord],
                                  want_dpdu: bool, want_dpdv: bool) {
        if want_dpdu || want_dpdv {
            self.eval_call("evalPatchesWithDerivatives", -1, coords.len());
        } else {
            self.eval_call("evalPatches", -1, coords.len());
        }
    }
    pub fn evaluate_patches_vertex_data(&mut self, coords: &[OpenSubdivPatchCoord]) {
        self.eval_call("evalPatchesVertexData", -1, coords.len());
    }
    pub fn evaluate_patches_face_varying(&mut self, ch: i32,
                                         coords: &[OpenSubdivPatchCoord]) {
        self.eval_call("evalPatchesFaceVarying", ch, coords.len());
    }
    /// getPatchMap outputs (buffer uploads are the named omission).
    pub fn get_patch_map(&self) -> PatchMapInfo { self.patch_map }
    pub fn has_vertex_data(&self) -> bool { self.implementation.has_vertex_data_flag }
    pub fn get_face_varying_source_offset(&self, _ch: i32) -> i32 {
        self.implementation.face_varying_source_offset
    }
    // GPU buffer accessors forward to the implementation (None on CPU).
    pub fn create_patch_arrays_buf(&self, gpu: bool) -> Option<u64> {
        if gpu { Some(1) } else { None }
    }
    pub fn get_patch_index_buf(&self, gpu: bool) -> Option<u64> {
        if gpu { Some(2) } else { None }
    }
    pub fn get_patch_param_buf(&self, gpu: bool) -> Option<u64> {
        if gpu { Some(3) } else { None }
    }
    pub fn get_source_buf(&self, gpu: bool) -> Option<u64> {
        if gpu { Some(4) } else { None }
    }
    pub fn get_source_data_buf(&self, gpu: bool) -> Option<u64> {
        if gpu { Some(5) } else { None }
    }
}

/// Creation plan for openSubdiv_createEvaluatorFromTopologyRefiner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatorCreationPlan {
    pub is_adaptive: bool,
    pub level: i32,
    pub consider_fvar_channels: bool,
    pub use_inf_sharp_patch: bool,
    pub stencil_generate_intermediate_levels: bool,
    pub stencil_generate_offsets: bool,
    pub has_varying_data: bool,
    pub num_face_varying_channels: i32,
    pub face_varying_width: i32,
    pub end_cap_gregory_basis: bool,
    pub generate_fvar_tables: bool,
    pub generate_fvar_legacy_linear_patches: bool,
    pub use_gpu_evaluator: bool,
    pub evaluator_cache_used: bool,
}

pub fn creation_plan(is_adaptive: bool, level: i32, num_fvar_channels: i32,
                     use_gpu: bool, cache_present: bool) -> EvaluatorCreationPlan {
    let has_fvar = num_fvar_channels != 0;
    EvaluatorCreationPlan {
        is_adaptive, level,
        consider_fvar_channels: has_fvar,
        use_inf_sharp_patch: true,
        stencil_generate_intermediate_levels: is_adaptive,
        stencil_generate_offsets: true,
        has_varying_data: false, // TODO upstream: base on topology
        num_face_varying_channels: num_fvar_channels,
        face_varying_width: 2,
        end_cap_gregory_basis: true, // ENDCAP_GREGORY_BASIS
        generate_fvar_tables: has_fvar,
        generate_fvar_legacy_linear_patches: false,
        use_gpu_evaluator: use_gpu,
        // Cache only consulted on the GPU path.
        evaluator_cache_used: use_gpu && cache_present,
    }
}

/// Stencil-table steps in creation order, incl. local-point appends.
pub fn creation_steps(plan: &EvaluatorCreationPlan,
                      has_local_point_stencils: bool,
                      fvar_local_point_present: &[bool]) -> Vec<&'static str> {
    let mut steps = vec![if plan.is_adaptive { "RefineAdaptive" } else { "RefineUniform" }];
    steps.push("StencilTableFactory::Create(vertex)");
    if plan.has_varying_data {
        steps.push("StencilTableFactory::Create(varying, INTERPOLATE_VARYING)");
    }
    for _ in 0..plan.num_face_varying_channels {
        steps.push("StencilTableFactory::Create(fvar, INTERPOLATE_FACE_VARYING)");
    }
    steps.push("PatchTableFactory::Create");
    if has_local_point_stencils {
        steps.push("AppendLocalPointStencilTable(vertex)");
    }
    if plan.has_varying_data {
        steps.push("AppendLocalPointStencilTable(varying)");
    }
    for present in fvar_local_point_present {
        // Face-varying append is attempted unconditionally; result used
        // only when non-null.
        steps.push(if *present {
            "AppendLocalPointStencilTableFaceVarying(replaced)"
        } else {
            "AppendLocalPointStencilTableFaceVarying(kept)"
        });
    }
    steps.push(if plan.use_gpu_evaluator { "new GpuEvalOutput" } else { "new CpuEvalOutput" });
    steps.push("new PatchMap");
    steps.push("new EvalOutputAPI");
    steps.push("delete stencil tables");
    steps
}

/// Null refiner (bad topology) or failed local-point append -> nullptr.
pub fn create_evaluator(has_refiner: bool, local_point_append_ok: bool,
                        plan: EvaluatorCreationPlan) -> Option<EvaluatorCreationPlan> {
    if !has_refiner { return None; }
    if !local_point_append_ok { return None; }
    Some(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stack_or_heap() {
        let mut a: StackOrHeapArray<i32, 4> = StackOrHeapArray::new();
        a.resize(3);
        assert!(!a.is_on_heap());
        a.data_mut()[0] = 7;
        a.resize(4); // >= N goes heap, copies
        assert!(a.is_on_heap());
        assert_eq!(a.data()[0], 7);
        a.resize(1); // shrink: size changes, allocation kept
        assert_eq!(a.size(), 1);
        assert!(a.is_on_heap());
    }
    #[test]
    fn api_routing() {
        let mut api = EvalOutputApi::default();
        api.evaluate_limit(0, 0.5, 0.5, false, false);
        api.evaluate_limit(0, 0.5, 0.5, true, false);
        assert_eq!(api.implementation.calls[0].kind, "evalPatches");
        assert_eq!(api.implementation.calls[1].kind, "evalPatchesWithDerivatives");
        let buf: Vec<u8> = [1.0f32, 2.0, 3.0, 9.0, 9.0, 9.0]
            .iter().flat_map(|f| f.to_ne_bytes()).collect();
        api.set_coarse_positions_from_buffer(&buf, 0, 12, 5, 2);
        let calls = &api.implementation.calls;
        assert_eq!(calls[calls.len() - 2].start_vertex, 5);
        assert_eq!(calls[calls.len() - 1].first_values, vec![9.0, 9.0, 9.0]);
    }
    #[test]
    fn plan_and_steps() {
        let plan = creation_plan(true, 3, 1, true, true);
        assert!(plan.stencil_generate_intermediate_levels);
        assert!(plan.evaluator_cache_used);
        let steps = creation_steps(&plan, true, &[true]);
        assert_eq!(steps[0], "RefineAdaptive");
        assert!(steps.contains(&"new GpuEvalOutput"));
        assert!(create_evaluator(false, true, plan.clone()).is_none());
        assert!(create_evaluator(true, false, plan).is_none());
    }
}
