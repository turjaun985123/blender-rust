//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/shaders/osd_eval_stencils_comp.glsl` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/shaders/osd_eval_stencils_comp.glsl";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written";

//! Stencil compute shader as a CPU mirror: one invocation per output
//! vertex in [batchStart, batchEnd), weighted sum over its stencil,
//! optional 1st derivatives. Includes upstream: gpu_shader_compat.hh,
//! osd_patch_defines.glsl before osd_patch_basis.glsl, osd_eval_infos.hh.

/// Compile-time defines injected by the kernel compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderDefines {
    pub length: usize,
    pub src_stride: usize,
    pub dst_stride: usize,
    pub work_group_size: u32,
    pub use_1st_derivatives: bool,
}
impl Default for ShaderDefines {
    fn default() -> Self {
        Self { length: 3, src_stride: 3, dst_stride: 3,
               work_group_size: 64, use_1st_derivatives: false }
    }
}

/// Vertex { float vertexData[LENGTH] } as a fixed-capacity record;
/// only the first `length` components are live.
pub const MAX_LENGTH: usize = 4;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex { pub data: [f32; MAX_LENGTH] }
impl Vertex {
    pub fn clear(&mut self) { self.data = [0.0; MAX_LENGTH]; }
    pub fn add_with_weight(&mut self, src: &Vertex, weight: f32, length: usize) {
        for i in 0..length { self.data[i] += weight * src.data[i]; }
    }
}

pub fn read_vertex(src: &[f32], src_offset: usize, index: usize,
                   defines: &ShaderDefines) -> Vertex {
    let base = src_offset + index * defines.src_stride;
    let mut v = Vertex::default();
    for i in 0..defines.length { v.data[i] = src[base + i]; }
    v
}
pub fn write_vertex(dst: &mut [f32], dst_offset: usize, index: usize,
                    v: &Vertex, defines: &ShaderDefines) {
    let base = dst_offset + index * defines.dst_stride;
    for i in 0..defines.length { dst[base + i] = v.data[i]; }
}
/// duDesc/dvDesc are int3 (offset, length, stride) push constants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DerivDesc { pub offset: usize, pub length: usize, pub stride: usize }
pub fn write_deriv(buffer: &mut [f32], desc: DerivDesc, index: usize,
                   v: &Vertex, length: usize) {
    let base = desc.offset + index * desc.stride;
    for i in 0..length { buffer[base + i] = v.data[i]; }
}

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh", "osd_patch_defines.glsl", "osd_patch_basis.glsl",
    "infos/osd_eval_infos.hh",
];

/// getGlobalInvocationIndex: x + y * (workGroupSize.x * numWorkGroups.x).
pub fn global_invocation_index(global_id_x: u32, global_id_y: u32,
                               work_group_size_x: u32, num_work_groups_x: u32) -> u32 {
    let invocations_per_row = work_group_size_x * num_work_groups_x;
    global_id_x + global_id_y * invocations_per_row
}

#[derive(Clone, Debug, Default)]
pub struct StencilBuffers {
    pub src_vertex_buffer: Vec<f32>,
    pub dst_vertex_buffer: Vec<f32>,
    pub sizes_buf: Vec<i32>,
    pub offsets_buf: Vec<i32>,
    pub indices_buf: Vec<i32>,
    pub weights_buf: Vec<f32>,
    pub du_buffer: Vec<f32>,
    pub dv_buffer: Vec<f32>,
    pub du_weights_buf: Vec<f32>,
    pub dv_weights_buf: Vec<f32>,
}

/// One shader invocation. Returns false when out of batch range.
#[allow(clippy::too_many_arguments)]
pub fn main_invocation(buffers: &mut StencilBuffers, defines: &ShaderDefines,
                       src_offset: usize, dst_offset: usize,
                       batch_start: i32, batch_end: i32,
                       global_index: u32,
                       du_desc: DerivDesc, dv_desc: DerivDesc) -> bool {
    let current = global_index as i32 + batch_start;
    if current >= batch_end { return false; }
    let current = current as usize;
    let mut dst = Vertex::default();
    dst.clear();
    let offset = buffers.offsets_buf[current] as usize;
    let size = buffers.sizes_buf[current] as usize;
    for stencil in 0..size {
        let vindex = offset + stencil;
        let src = read_vertex(&buffers.src_vertex_buffer, src_offset,
                              buffers.indices_buf[vindex] as usize, defines);
        dst.add_with_weight(&src, buffers.weights_buf[vindex], defines.length);
    }
    write_vertex(&mut buffers.dst_vertex_buffer, dst_offset, current, &dst, defines);

    if defines.use_1st_derivatives {
        let mut du = Vertex::default();
        let mut dv = Vertex::default();
        du.clear();
        dv.clear();
        for i in 0..size {
            let src = read_vertex(&buffers.src_vertex_buffer, src_offset,
                                  buffers.indices_buf[offset + i] as usize, defines);
            du.add_with_weight(&src, buffers.du_weights_buf[offset + i], defines.length);
            dv.add_with_weight(&src, buffers.dv_weights_buf[offset + i], defines.length);
        }
        if du_desc.length > 0 {
            write_deriv(&mut buffers.du_buffer, du_desc, current, &du, defines.length);
        }
        if dv_desc.length > 0 {
            write_deriv(&mut buffers.dv_buffer, dv_desc, current, &dv, defines.length);
        }
    }
    true
}

/// Whole dispatch: invocations for the full batch.
#[allow(clippy::too_many_arguments)]
pub fn dispatch(buffers: &mut StencilBuffers, defines: &ShaderDefines,
                src_offset: usize, dst_offset: usize,
                batch_start: i32, batch_end: i32,
                du_desc: DerivDesc, dv_desc: DerivDesc) {
    let count = (batch_end - batch_start).max(0) as u32;
    for i in 0..count {
        main_invocation(buffers, defines, src_offset, dst_offset,
                        batch_start, batch_end, i, du_desc, dv_desc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stencil_average_and_derivatives() {
        let defines = ShaderDefines { use_1st_derivatives: true, ..Default::default() };
        let mut b = StencilBuffers {
            src_vertex_buffer: vec![0.0, 0.0, 0.0, 2.0, 4.0, 6.0],
            dst_vertex_buffer: vec![0.0; 3],
            sizes_buf: vec![2], offsets_buf: vec![0],
            indices_buf: vec![0, 1], weights_buf: vec![0.5, 0.5],
            du_buffer: vec![0.0; 3], dv_buffer: vec![0.0; 3],
            du_weights_buf: vec![-1.0, 1.0], dv_weights_buf: vec![0.0, 0.0],
        };
        let desc = DerivDesc { offset: 0, length: 3, stride: 3 };
        dispatch(&mut b, &defines, 0, 0, 0, 1, desc, desc);
        assert_eq!(b.dst_vertex_buffer, vec![1.0, 2.0, 3.0]);
        assert_eq!(b.du_buffer, vec![2.0, 4.0, 6.0]);
        assert_eq!(global_invocation_index(3, 2, 64, 4), 3 + 2 * 256);
        // Out-of-batch invocation is a no-op.
        assert!(!main_invocation(&mut b, &defines, 0, 0, 0, 1, 5, desc, desc));
    }
}
