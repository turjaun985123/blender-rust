//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/eval_output.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/eval_output.h";
pub const ORIGINAL_LINES: u32 = 664;
pub const STATUS: &str = "written-partial: OpenSubdiv Osd evaluator calls (EvalStencils/EvalPatches/EvalPatchesVarying/EvalPatchesFaceVarying, convertToCompatibleStencilTable, GetEvaluator cache) are trait stand-ins; buffer/descriptor/offset logic ported";

//! VolatileEvalOutput template logic: coarse+refined buffers, descriptor
//! arithmetic (incl. the adaptive vs non-adaptive face-varying offset
//! rule), settings-driven vertex-data allocation, and dispatch order in
//! refine()/evalPatches*().

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferDescriptor { pub offset: i32, pub length: i32, pub stride: i32 }
impl BufferDescriptor {
    pub fn new(offset: i32, length: i32, stride: i32) -> Self {
        Self { offset, length, stride }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PatchCoord {
    pub array_index: i32, pub patch_index: i32, pub vert_index: i32,
    pub u: f32, pub v: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvaluatorSettings { pub num_vertex_data: i32 }

/// StencilTable facts the template reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StencilTableInfo {
    pub num_control_vertices: i32,
    pub num_stencils: i32,
}
impl StencilTableInfo {
    pub fn num_total_vertices(&self) -> i32 {
        self.num_control_vertices + self.num_stencils
    }
}

/// CPU-side vertex buffer stand-in (CpuVertexBuffer / GPUVertexBuffer
/// share this shape: element_count floats per vertex).
#[derive(Clone, Debug, Default)]
pub struct VertexBuffer {
    pub element_count: i32,
    pub data: Vec<f32>,
}
impl VertexBuffer {
    pub fn create(element_count: i32, num_vertices: i32) -> Self {
        Self {
            element_count,
            data: vec![0.0; (element_count.max(0) * num_vertices.max(0)) as usize],
        }
    }
    pub fn num_vertices(&self) -> i32 {
        if self.element_count == 0 { 0 }
        else { self.data.len() as i32 / self.element_count }
    }
    pub fn update_data(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32) {
        let start = (start_vertex * self.element_count) as usize;
        let len = (num_vertices * self.element_count) as usize;
        let n = len.min(src.len()).min(self.data.len().saturating_sub(start));
        if start < self.data.len() {
            self.data[start..start + n].copy_from_slice(&src[..n]);
        }
    }
}

/// RawDataWrapperBuffer: existing memory as an OpenSubdiv buffer.
pub struct RawDataWrapperBuffer<'a, T> { pub data: &'a mut [T] }
impl<'a, T> RawDataWrapperBuffer<'a, T> {
    pub fn new(data: &'a mut [T]) -> Self { Self { data } }
    pub fn bind_cpu_buffer(&mut self) -> &mut [T] { self.data }
    pub fn get_vertex_buffer(&self) -> Option<u64> { None } // nullptr upstream
}
pub struct RawDataWrapperVertexBuffer<'a, T> {
    pub inner: RawDataWrapperBuffer<'a, T>,
    pub num_vertices: i32,
}
impl<'a, T> RawDataWrapperVertexBuffer<'a, T> {
    pub fn new(data: &'a mut [T], num_vertices: i32) -> Self {
        Self { inner: RawDataWrapperBuffer::new(data), num_vertices }
    }
    pub fn get_num_vertices(&self) -> i32 { self.num_vertices }
}
/// ConstPatchCoordWrapperBuffer.
pub struct ConstPatchCoordWrapperBuffer<'a> {
    pub coords: &'a [PatchCoord],
}
impl<'a> ConstPatchCoordWrapperBuffer<'a> {
    pub fn new(coords: &'a [PatchCoord]) -> Self { Self { coords } }
    pub fn get_num_vertices(&self) -> i32 { self.coords.len() as i32 }
}

/// Evaluator operations the template calls (Osd::*Evaluator stand-in).
/// Each records the descriptors it was invoked with so dispatch logic is
/// observable; real stencil/patch math is the named omission.
#[derive(Clone, Debug, Default)]
pub struct EvaluatorCall {
    pub kind: &'static str,
    pub src_desc: BufferDescriptor,
    pub dst_desc: BufferDescriptor,
    pub channel: i32,
    pub num_patch_coords: i32,
}
#[derive(Clone, Debug, Default)]
pub struct EvaluatorStandIn { pub calls: Vec<EvaluatorCall> }
impl EvaluatorStandIn {
    fn record(&mut self, kind: &'static str, src: BufferDescriptor,
              dst: BufferDescriptor, channel: i32, n: i32) {
        self.calls.push(EvaluatorCall {
            kind, src_desc: src, dst_desc: dst, channel, num_patch_coords: n,
        });
    }
    pub fn eval_stencils(&mut self, src: BufferDescriptor, dst: BufferDescriptor) {
        self.record("EvalStencils", src, dst, -1, 0);
    }
    pub fn eval_patches(&mut self, src: BufferDescriptor, dst: BufferDescriptor, n: i32) {
        self.record("EvalPatches", src, dst, -1, n);
    }
    pub fn eval_patches_varying(&mut self, src: BufferDescriptor,
                                dst: BufferDescriptor, n: i32) {
        self.record("EvalPatchesVarying", src, dst, -1, n);
    }
    pub fn eval_patches_face_varying(&mut self, src: BufferDescriptor,
                                     dst: BufferDescriptor, channel: i32, n: i32) {
        self.record("EvalPatchesFaceVarying", src, dst, channel, n);
    }
}

/// FaceVaryingVolatileEval for one channel.
#[derive(Clone, Debug)]
pub struct FaceVaryingVolatileEval {
    pub face_varying_channel: i32,
    pub src_face_varying_desc: BufferDescriptor,
    pub num_coarse_face_varying_vertices: i32,
    pub src_face_varying_data: VertexBuffer,
    pub is_adaptive: bool,
}
impl FaceVaryingVolatileEval {
    pub fn new(channel: i32, stencils: StencilTableInfo, face_varying_width: i32,
               is_adaptive: bool) -> Self {
        Self {
            face_varying_channel: channel,
            src_face_varying_desc: BufferDescriptor::new(
                0, face_varying_width, face_varying_width),
            num_coarse_face_varying_vertices: stencils.num_control_vertices,
            // Buffer element count is hard-coded 2 upstream.
            src_face_varying_data: VertexBuffer::create(2, stencils.num_total_vertices()),
            is_adaptive,
        }
    }
    pub fn update_data(&mut self, src: &[f32], start: i32, num: i32) {
        self.src_face_varying_data.update_data(src, start, num);
    }
    pub fn refine(&mut self, eval: &mut EvaluatorStandIn) {
        let mut dst = self.src_face_varying_desc;
        dst.offset += self.num_coarse_face_varying_vertices * self.src_face_varying_desc.stride;
        // In-place: output directly after coarse vertices (adaptive need).
        eval.eval_stencils(self.src_face_varying_desc, dst);
    }
    pub fn eval_patches(&mut self, eval: &mut EvaluatorStandIn,
                        coords: &[PatchCoord], _out: &mut [f32]) {
        let desc = BufferDescriptor::new(0, 2, 2);
        let src_desc = self.src_varying_desc();
        eval.eval_patches_face_varying(
            src_desc, desc, self.face_varying_channel, coords.len() as i32);
    }
    pub fn get_face_varying_source_offset(&self) -> i32 {
        self.src_varying_desc().offset
    }
    /// Adaptive: coarse+intermediate levels stay (offset 0). Non-adaptive:
    /// skip coarse vertices, OSD expects a single level in the buffer.
    pub fn src_varying_desc(&self) -> BufferDescriptor {
        let mut desc = self.src_face_varying_desc;
        if !self.is_adaptive {
            desc.offset +=
                self.num_coarse_face_varying_vertices * self.src_face_varying_desc.stride;
        }
        desc
    }
}

/// VolatileEvalOutput: positions + varying + optional vertex data +
/// per-channel face-varying evaluators.
#[derive(Clone, Debug)]
pub struct VolatileEvalOutput {
    pub src_data: VertexBuffer,
    pub src_varying_data: VertexBuffer,
    pub src_vertex_data: Option<VertexBuffer>,
    pub src_desc: BufferDescriptor,
    pub src_varying_desc: BufferDescriptor,
    pub src_vertex_data_desc: BufferDescriptor,
    pub num_coarse_vertices: i32,
    pub face_varying_width: i32,
    pub face_varying_evaluators: Vec<FaceVaryingVolatileEval>,
    pub is_adaptive: bool,
}

impl VolatileEvalOutput {
    pub fn new(vertex_stencils: StencilTableInfo,
               all_face_varying_stencils: &[StencilTableInfo],
               face_varying_width: i32, is_adaptive: bool) -> Self {
        let num_total = vertex_stencils.num_total_vertices();
        Self {
            src_data: VertexBuffer::create(3, num_total),
            src_varying_data: VertexBuffer::create(3, num_total),
            src_vertex_data: None,
            src_desc: BufferDescriptor::new(0, 3, 3),
            src_varying_desc: BufferDescriptor::new(0, 3, 3),
            src_vertex_data_desc: BufferDescriptor::new(0, 0, 0),
            num_coarse_vertices: vertex_stencils.num_control_vertices,
            face_varying_width,
            face_varying_evaluators: all_face_varying_stencils.iter().enumerate()
                .map(|(ch, s)| FaceVaryingVolatileEval::new(
                    ch as i32, *s, face_varying_width, is_adaptive))
                .collect(),
            is_adaptive,
        }
    }

    pub fn update_settings(&mut self, settings: &EvaluatorSettings) {
        if settings.num_vertex_data != self.src_vertex_data_desc.length {
            self.src_vertex_data = if settings.num_vertex_data > 0 {
                Some(VertexBuffer::create(
                    settings.num_vertex_data, self.src_data.num_vertices()))
            } else { None };
            self.src_vertex_data_desc = BufferDescriptor::new(
                0, settings.num_vertex_data, settings.num_vertex_data);
        }
    }
    pub fn update_data(&mut self, src: &[f32], start: i32, num: i32) {
        self.src_data.update_data(src, start, num);
    }
    pub fn update_varying_data(&mut self, src: &[f32], start: i32, num: i32) {
        self.src_varying_data.update_data(src, start, num);
    }
    pub fn update_vertex_data(&mut self, src: &[f32], start: i32, num: i32) {
        if let Some(buf) = &mut self.src_vertex_data {
            buf.update_data(src, start, num);
        }
    }
    pub fn update_face_varying_data(&mut self, channel: i32, src: &[f32],
                                    start: i32, num: i32) {
        assert!(channel >= 0 && (channel as usize) < self.face_varying_evaluators.len());
        self.face_varying_evaluators[channel as usize].update_data(src, start, num);
    }
    pub fn has_varying_data(&self) -> bool { false } // TODO upstream, hard-coded
    pub fn has_face_varying_data(&self) -> bool {
        !self.face_varying_evaluators.is_empty()
    }
    pub fn has_vertex_data(&self) -> bool { self.src_vertex_data.is_some() }

    fn dst_desc(&self, src: BufferDescriptor) -> BufferDescriptor {
        let mut dst = src;
        dst.offset += self.num_coarse_vertices * src.stride;
        dst
    }

    pub fn refine(&mut self, eval: &mut EvaluatorStandIn) {
        eval.eval_stencils(self.src_desc, self.dst_desc(self.src_desc));
        if self.src_vertex_data.is_some() {
            let d = self.src_vertex_data_desc;
            eval.eval_stencils(d, self.dst_desc(d));
        }
        if self.has_varying_data() {
            eval.eval_stencils(self.src_varying_desc, self.dst_desc(self.src_varying_desc));
        }
        if self.has_face_varying_data() {
            for fv in &mut self.face_varying_evaluators { fv.refine(eval); }
        }
    }

    pub fn eval_patches(&mut self, eval: &mut EvaluatorStandIn,
                        coords: &[PatchCoord], _p: &mut [f32]) {
        eval.eval_patches(self.src_desc, BufferDescriptor::new(0, 3, 3),
                          coords.len() as i32);
    }
    pub fn eval_patches_with_derivatives(&mut self, eval: &mut EvaluatorStandIn,
                                         coords: &[PatchCoord], _p: &mut [f32],
                                         dpdu: &mut [f32], dpdv: &mut [f32]) {
        assert!(!dpdu.is_empty() && !dpdv.is_empty());
        // P/du/dv descriptors all (0,3,3) upstream.
        eval.eval_patches(self.src_desc, BufferDescriptor::new(0, 3, 3),
                          coords.len() as i32);
    }
    pub fn eval_patches_varying(&mut self, eval: &mut EvaluatorStandIn,
                                coords: &[PatchCoord], _out: &mut [f32]) {
        // Varying output descriptor is (3,3,6): after position in a
        // 6-float interleaved record.
        eval.eval_patches_varying(self.src_varying_desc,
                                  BufferDescriptor::new(3, 3, 6),
                                  coords.len() as i32);
    }
    pub fn eval_patches_vertex_data(&mut self, eval: &mut EvaluatorStandIn,
                                    coords: &[PatchCoord], _out: &mut [f32]) {
        let len = self.src_vertex_data_desc.length;
        eval.eval_patches(self.src_vertex_data_desc,
                          BufferDescriptor::new(0, len, len),
                          coords.len() as i32);
    }
    pub fn eval_patches_face_varying(&mut self, eval: &mut EvaluatorStandIn,
                                     channel: i32, coords: &[PatchCoord],
                                     out: &mut [f32]) {
        assert!(channel >= 0 && (channel as usize) < self.face_varying_evaluators.len());
        self.face_varying_evaluators[channel as usize].eval_patches(eval, coords, out);
    }
    pub fn get_face_varying_source_offset(&self, channel: i32) -> i32 {
        self.face_varying_evaluators[channel as usize].get_face_varying_source_offset()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make(adaptive: bool) -> VolatileEvalOutput {
        VolatileEvalOutput::new(
            StencilTableInfo { num_control_vertices: 4, num_stencils: 5 },
            &[StencilTableInfo { num_control_vertices: 4, num_stencils: 5 }],
            2, adaptive)
    }
    #[test]
    fn buffers_and_offsets() {
        let mut out = make(false);
        assert_eq!(out.src_data.num_vertices(), 9);
        // Non-adaptive fvar offset skips 4 coarse * stride 2.
        assert_eq!(out.get_face_varying_source_offset(0), 8);
        let out_a = make(true);
        assert_eq!(out_a.get_face_varying_source_offset(0), 0);
        assert!(!out.has_vertex_data());
        out.update_settings(&EvaluatorSettings { num_vertex_data: 1 });
        assert!(out.has_vertex_data());
        out.update_settings(&EvaluatorSettings { num_vertex_data: 0 });
        assert!(!out.has_vertex_data());
    }
    #[test]
    fn refine_dispatch_order() {
        let mut out = make(true);
        out.update_settings(&EvaluatorSettings { num_vertex_data: 2 });
        let mut eval = EvaluatorStandIn::default();
        out.refine(&mut eval);
        // positions, vertex data, face-varying (varying hard-off).
        assert_eq!(eval.calls.len(), 3);
        assert_eq!(eval.calls[0].dst_desc.offset, 4 * 3);
        assert_eq!(eval.calls[1].dst_desc.offset, 4 * 2);
    }
}
