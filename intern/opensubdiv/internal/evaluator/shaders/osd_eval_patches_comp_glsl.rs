//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/shaders/osd_eval_patches_comp.glsl` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/shaders/osd_eval_patches_comp.glsl";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: OsdEvaluatePatchBasis/OsdPatchParamIsRegular from osd_patch_basis.glsl (OpenSubdiv GLSL) are stand-in inputs; invocation/index/accumulation logic ported";

//! Patch compute shader as a CPU mirror: one invocation per patch
//! coord, basis weights (max 20 control points) accumulated over the
//! patch's control vertices, optional 1st derivatives.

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
/// Basis weight arrays are float[20] upstream.
pub const MAX_PATCH_POINTS: usize = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OsdPatchCoord {
    pub array_index: i32, pub patch_index: i32, pub s: f32, pub t: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsdPatchArray {
    pub desc: i32, pub reg_desc: i32,
    pub index_base: i32, pub stride: i32, pub primitive_id_base: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsdPatchParam {
    pub face_id: i32, pub depth: i32, pub is_regular: bool,
}

/// Basis evaluation result (OsdEvaluatePatchBasis stand-in output).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatchBasis {
    pub n_points: usize,
    pub w_p: [f32; MAX_PATCH_POINTS],
    pub w_du: [f32; MAX_PATCH_POINTS],
    pub w_dv: [f32; MAX_PATCH_POINTS],
    pub w_duu: [f32; MAX_PATCH_POINTS],
    pub w_duv: [f32; MAX_PATCH_POINTS],
    pub w_dvv: [f32; MAX_PATCH_POINTS],
}
impl Default for PatchBasis {
    fn default() -> Self {
        Self { n_points: 0, w_p: [0.0; MAX_PATCH_POINTS], w_du: [0.0; MAX_PATCH_POINTS],
               w_dv: [0.0; MAX_PATCH_POINTS], w_duu: [0.0; MAX_PATCH_POINTS],
               w_duv: [0.0; MAX_PATCH_POINTS], w_dvv: [0.0; MAX_PATCH_POINTS] }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PatchBuffers {
    pub src_vertex_buffer: Vec<f32>,
    pub dst_vertex_buffer: Vec<f32>,
    pub patch_coords: Vec<OsdPatchCoord>,
    pub patch_array_buffer: Vec<OsdPatchArray>,
    pub patch_param_buffer: Vec<OsdPatchParam>,
    pub patch_index_buffer: Vec<i32>,
    pub du_buffer: Vec<f32>,
    pub dv_buffer: Vec<f32>,
}

/// Patch type selection: regular patches use regDesc, others desc.
pub fn patch_type(array: &OsdPatchArray, param: &OsdPatchParam) -> i32 {
    if param.is_regular { array.reg_desc } else { array.desc }
}
/// indexBase = array.indexBase + array.stride*(patchIndex-primitiveIdBase)
pub fn index_base(array: &OsdPatchArray, coord: &OsdPatchCoord) -> i32 {
    array.index_base + array.stride * (coord.patch_index - array.primitive_id_base)
}

/// One invocation; `evaluate_basis` stands in for OsdEvaluatePatchBasis.
/// Note: upstream uses gl_GlobalInvocationID.x only (no batch offset),
/// and computes du/dv accumulation unconditionally, writing them only
/// under the derivatives define + non-zero desc length. duu/duv/dvv are
/// cleared but never accumulated/written in this shader.
#[allow(clippy::too_many_arguments)]
pub fn main_invocation<F>(buffers: &mut PatchBuffers, defines: &ShaderDefines,
                          src_offset: usize, dst_offset: usize,
                          current: usize,
                          du_desc: DerivDesc, dv_desc: DerivDesc,
                          evaluate_basis: F)
where F: Fn(i32, &OsdPatchParam, f32, f32) -> PatchBasis {
    let coord = buffers.patch_coords[current];
    let array = buffers.patch_array_buffer[coord.array_index as usize];
    let param = buffers.patch_param_buffer[coord.patch_index as usize];
    let basis = evaluate_basis(patch_type(&array, &param), &param, coord.s, coord.t);

    let mut dst = Vertex::default();
    let mut du = Vertex::default();
    let mut dv = Vertex::default();
    dst.clear(); du.clear(); dv.clear();
    let base = index_base(&array, &coord);
    for cv in 0..basis.n_points {
        let index = buffers.patch_index_buffer[(base + cv as i32) as usize] as usize;
        let src = read_vertex(&buffers.src_vertex_buffer, src_offset, index, defines);
        dst.add_with_weight(&src, basis.w_p[cv], defines.length);
        du.add_with_weight(&src, basis.w_du[cv], defines.length);
        dv.add_with_weight(&src, basis.w_dv[cv], defines.length);
    }
    write_vertex(&mut buffers.dst_vertex_buffer, dst_offset, current, &dst, defines);
    if defines.use_1st_derivatives {
        if du_desc.length > 0 {
            write_deriv(&mut buffers.du_buffer, du_desc, current, &du, defines.length);
        }
        if dv_desc.length > 0 {
            write_deriv(&mut buffers.dv_buffer, dv_desc, current, &dv, defines.length);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patch_invocation() {
        let defines = ShaderDefines { use_1st_derivatives: true, ..Default::default() };
        let mut b = PatchBuffers {
            src_vertex_buffer: vec![0.0, 0.0, 0.0, 4.0, 0.0, 0.0],
            dst_vertex_buffer: vec![0.0; 3],
            patch_coords: vec![OsdPatchCoord {
                array_index: 0, patch_index: 5, s: 0.5, t: 0.5 }],
            patch_array_buffer: vec![OsdPatchArray {
                desc: 1, reg_desc: 2, index_base: 0, stride: 2, primitive_id_base: 5 }],
            patch_param_buffer: {
                let mut v = vec![OsdPatchParam::default(); 6];
                v[5].is_regular = true;
                v
            },
            patch_index_buffer: vec![0, 1],
            du_buffer: vec![0.0; 3], dv_buffer: vec![0.0; 3],
        };
        let desc = DerivDesc { offset: 0, length: 3, stride: 3 };
        main_invocation(&mut b, &defines, 0, 0, 0, desc, desc, |ty, _, _, _| {
            assert_eq!(ty, 2); // regular -> reg_desc
            let mut basis = PatchBasis { n_points: 2, ..Default::default() };
            basis.w_p[0] = 0.5; basis.w_p[1] = 0.5;
            basis.w_du[0] = -1.0; basis.w_du[1] = 1.0;
            basis
        });
        assert_eq!(b.dst_vertex_buffer, vec![2.0, 0.0, 0.0]);
        assert_eq!(b.du_buffer, vec![4.0, 0.0, 0.0]);
    }
}
