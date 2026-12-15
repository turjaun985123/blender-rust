//! Rust port of upstream Blender file `intern/opensubdiv/opensubdiv_evaluator.hh` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/opensubdiv_evaluator.hh";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial: EvalOutput implementation and PatchMap/PatchTable objects are stand-ins (definitions in evaluator_impl/eval_output/patch_map ports); GPU buffer handles are opaque ids";

//! EvalOutputAPI: the public evaluator surface over an anonymous
//! implementation, plus OpenSubdiv_Evaluator ownership bundle.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpenSubdivEvaluator { Cpu = 0, Gpu = 1 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PatchCoord { pub ptex_face: i32, pub u: f32, pub v: f32 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvaluatorSettings { pub num_vertex_data: i32 }

/// Opaque GPU buffer handle stand-ins (gpu::StorageBuf / gpu::VertBuf).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageBufHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VertBufHandle(pub u64);

/// The anonymous implementation interface (EvalOutputAPI::EvalOutput),
/// as a trait so CPU/GPU outputs plug in identically.
pub trait EvalOutputImpl {
    fn update_settings(&mut self, settings: &EvaluatorSettings);
    fn update_data(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32);
    fn update_varying_data(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32);
    fn update_vertex_data(&mut self, src: &[f32], start_vertex: i32, num_vertices: i32);
    fn update_face_varying_data(&mut self, channel: i32, src: &[f32],
                                start_vertex: i32, num_vertices: i32);
    fn refine(&mut self);
    fn eval_patches(&mut self, coords: &[PatchCoord], out: &mut [f32]);
    fn eval_patches_with_derivatives(&mut self, coords: &[PatchCoord],
                                     p: &mut [f32], dpdu: &mut [f32], dpdv: &mut [f32]);
    fn eval_patches_varying(&mut self, coords: &[PatchCoord], out: &mut [f32]);
    fn eval_patches_vertex_data(&mut self, coords: &[PatchCoord], out: &mut [f32]);
    fn eval_patches_face_varying(&mut self, channel: i32, coords: &[PatchCoord],
                                 out: &mut [f32]);
    // GPU-only accessors; default nullptr/0 upstream.
    fn create_patch_arrays_buf(&mut self) -> Option<StorageBufHandle> { None }
    fn get_patch_index_buf(&mut self) -> Option<StorageBufHandle> { None }
    fn get_patch_param_buf(&mut self) -> Option<StorageBufHandle> { None }
    fn get_source_buf(&mut self) -> Option<VertBufHandle> { None }
    fn get_source_data_buf(&mut self) -> Option<VertBufHandle> { None }
    fn create_face_varying_patch_array_buf(&mut self, _ch: i32)
        -> Option<StorageBufHandle> { None }
    fn get_face_varying_patch_index_buf(&mut self, _ch: i32)
        -> Option<StorageBufHandle> { None }
    fn get_face_varying_patch_param_buf(&mut self, _ch: i32)
        -> Option<StorageBufHandle> { None }
    fn get_face_varying_source_buf(&mut self, _ch: i32) -> Option<VertBufHandle> { None }
    fn get_face_varying_source_offset(&self, _ch: i32) -> i32 { 0 }
    fn has_vertex_data(&self) -> bool { false }
}

/// PatchMap facts exposed through getPatchMap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchMapInfo {
    pub min_patch_face: i32,
    pub max_patch_face: i32,
    pub max_depth: i32,
    pub patches_are_triangular: bool,
}

pub struct EvalOutputApi {
    pub implementation: Box<dyn EvalOutputImpl>,
    /// Referenced, not owned upstream; info snapshot here.
    pub patch_map: PatchMapInfo,
}

impl EvalOutputApi {
    pub fn new(implementation: Box<dyn EvalOutputImpl>, patch_map: PatchMapInfo) -> Self {
        Self { implementation, patch_map }
    }
    pub fn set_settings(&mut self, s: &EvaluatorSettings) {
        self.implementation.update_settings(s);
    }
    pub fn set_coarse_positions(&mut self, pos: &[f32], start: i32, num: i32) {
        self.implementation.update_data(pos, start, num);
    }
    pub fn set_vertex_data(&mut self, d: &[f32], start: i32, num: i32) {
        self.implementation.update_vertex_data(d, start, num);
    }
    pub fn set_varying_data(&mut self, d: &[f32], start: i32, num: i32) {
        self.implementation.update_varying_data(d, start, num);
    }
    pub fn set_face_varying_data(&mut self, ch: i32, d: &[f32], start: i32, num: i32) {
        self.implementation.update_face_varying_data(ch, d, start, num);
    }
    /// Strided-buffer variants: one vertex at a time from
    /// buffer + start_offset + i*stride (byte offsets upstream).
    pub fn set_coarse_positions_from_buffer(&mut self, buffer: &[u8], start_offset: usize,
                                            stride: usize, start_vertex: i32, num: i32) {
        for i in 0..num {
            let off = start_offset + i as usize * stride;
            let v = read_f32x3(buffer, off);
            self.implementation.update_data(&v, start_vertex + i, 1);
        }
    }
    pub fn set_varying_data_from_buffer(&mut self, buffer: &[u8], start_offset: usize,
                                        stride: usize, start_vertex: i32, num: i32) {
        for i in 0..num {
            let off = start_offset + i as usize * stride;
            let v = read_f32x3(buffer, off);
            self.implementation.update_varying_data(&v, start_vertex + i, 1);
        }
    }
    pub fn set_face_varying_data_from_buffer(&mut self, ch: i32, buffer: &[u8],
                                             start_offset: usize, stride: usize,
                                             start_vertex: i32, num: i32) {
        for i in 0..num {
            let off = start_offset + i as usize * stride;
            let v = read_f32x2(buffer, off);
            self.implementation.update_face_varying_data(ch, &v, start_vertex + i, 1);
        }
    }
    pub fn refine(&mut self) { self.implementation.refine(); }
    pub fn get_patch_map(&self) -> PatchMapInfo { self.patch_map }
    pub fn has_vertex_data(&self) -> bool { self.implementation.has_vertex_data() }
    pub fn get_face_varying_source_offset(&self, ch: i32) -> i32 {
        self.implementation.get_face_varying_source_offset(ch)
    }
}

fn read_f32(buffer: &[u8], off: usize) -> f32 {
    let mut b = [0u8; 4];
    if off + 4 <= buffer.len() { b.copy_from_slice(&buffer[off..off + 4]); }
    f32::from_ne_bytes(b)
}
fn read_f32x3(buffer: &[u8], off: usize) -> [f32; 3] {
    [read_f32(buffer, off), read_f32(buffer, off + 4), read_f32(buffer, off + 8)]
}
fn read_f32x2(buffer: &[u8], off: usize) -> [f32; 2] {
    [read_f32(buffer, off), read_f32(buffer, off + 4)]
}

/// Ownership bundle; destructor deletes eval_output, patch_map, patch_table.
pub struct OpenSubdivEvaluatorStruct {
    pub eval_output: Option<EvalOutputApi>,
    pub patch_map: Option<PatchMapInfo>,
    /// PatchTable stand-in: total patch count.
    pub patch_table_num_patches: Option<i32>,
    pub evaluator_type: OpenSubdivEvaluator,
}
impl Default for OpenSubdivEvaluatorStruct {
    fn default() -> Self {
        Self { eval_output: None, patch_map: None, patch_table_num_patches: None,
               evaluator_type: OpenSubdivEvaluator::Cpu }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strided_read() {
        let mut buf = vec![0u8; 32];
        buf[8..12].copy_from_slice(&1.5f32.to_ne_bytes());
        assert_eq!(read_f32x3(&buf, 8)[0], 1.5);
        assert_eq!(OpenSubdivEvaluatorStruct::default().evaluator_type,
                   OpenSubdivEvaluator::Cpu);
    }
}
