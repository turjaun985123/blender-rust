//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/gpu_shader_binder.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/gpu_shader_binder.cc";
pub const ORIGINAL_LINES: u32 = 626;
pub const STATUS: &str = "written-partial: GPU resource creation/binding recorded as a bind plan, no GPU calls";

/// Curve-mapping data uploaded to the GPU (one entry per channel table).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveMapData {
    pub mintable: [f32; 4], pub range: [f32; 4],
    pub ext_in_x: [f32; 4], pub ext_in_y: [f32; 4],
    pub ext_out_x: [f32; 4], pub ext_out_y: [f32; 4],
    pub first_x: [f32; 4], pub first_y: [f32; 4],
    pub last_x: [f32; 4], pub last_y: [f32; 4],
    pub black: [f32; 4], pub bwmul: [f32; 4],
    pub lut_size: i32, pub use_extend_extrapolate: bool,
}
pub const CUMA_EXTEND_EXTRAPOLATE: i32 = 1 << 4;
/// Rasterize per-channel tables into an interleaved RGBA LUT.
pub fn rasterize_curve_mapping(tables: &[Vec<f32>; 4]) -> (Vec<f32>, i32) {
    let size = tables.iter().map(|t| t.len()).max().unwrap_or(0);
    let mut lut = vec![0.0f32; size * 4];
    for ch in 0..4 {
        for (i, v) in tables[ch].iter().enumerate() { lut[i * 4 + ch] = *v; }
    }
    (lut, size as i32)
}
/// Cache identity used upstream: address plus change timestamp.
pub fn curve_mapping_cache_id(address: usize, changed_timestamp: usize) -> usize {
    address.wrapping_add(changed_timestamp)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuParameters {
    pub dither: f32, pub exponent: f32, pub opacity: f32,
    pub use_predivide: bool, pub do_overlay_merge: bool, pub use_hdr_display: bool,
    pub scene_linear_matrix: [[f32; 4]; 4],
}
impl GpuParameters {
    /// Returns true when any field changed (uniform buffer needs update).
    pub fn update(&mut self, other: &GpuParameters) -> bool {
        if self == other { return false; }
        *self = other.clone();
        true
    }
}
pub fn scene_linear_matrix(scale: f32, white_balance: Option<[[f32; 3]; 3]>) -> [[f32; 4]; 4] {
    let mut m = [[scale,0.0,0.0,0.0],[0.0,scale,0.0,0.0],
                 [0.0,0.0,scale,0.0],[0.0,0.0,0.0,1.0]];
    if let Some(wb) = white_balance {
        // matrix = scale-identity * white-balance (3x3 part)
        for i in 0..3 { for j in 0..3 { m[i][j] = scale * wb[i][j]; } }
    }
    m
}
/// Comment out `uniform ` declarations in generated OCIO source.
pub fn source_comment_out_uniforms(source: &mut String) {
    let mut index = 0usize;
    while let Some(rel) = source[index..].find("uniform ") {
        let pos = index + rel;
        source.replace_range(pos..pos + 2, "//");
        index = pos + 2;
    }
}
/// Process generated fragment source: comment uniforms, prepend resource
/// declarations, fix the Metal vec3 comparison.
pub fn process_source(mut source: String, resource_declarations: &str) -> String {
    source_comment_out_uniforms(&mut source);
    let mut out = String::with_capacity(resource_declarations.len() + source.len());
    out.push_str(resource_declarations);
    out.push_str(&source);
    out.replace("if ( gamma != vec3(1., 1., 1.) )",
                "if (! all(equal(gamma, vec3(1., 1., 1.))) )")
}
#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue { Bool(bool), Int(i32), Float(f32), Float3([f32; 3]),
    FloatVec(Vec<f32>), IntVec(Vec<i32>) }
/// Pack LUT uniforms into vec4 slots and emit the typedef/define block.
pub fn pack_lut_uniforms(uniforms: &[(String, UniformValue)]) -> (Vec<[f32; 4]>, String) {
    let mut data = Vec::with_capacity(uniforms.len());
    let mut decl = String::from("struct OCIO_GPULutParameters {\n");
    for (i, _) in uniforms.iter().enumerate() {
        decl.push_str(&format!("  vec4 var{i};\n"));
    }
    decl.push_str("};\n");
    for (i, (name, value)) in uniforms.iter().enumerate() {
        let (mut slot, len) = match value {
            UniformValue::Bool(b) => ([if *b {1.0} else {0.0},0.0,0.0,0.0], 1),
            UniformValue::Int(v) => ([*v as f32,0.0,0.0,0.0], 1),
            UniformValue::Float(v) => ([*v,0.0,0.0,0.0], 1),
            UniformValue::Float3(v) => ([v[0],v[1],v[2],0.0], 3),
            UniformValue::FloatVec(v) => {
                let mut s = [0.0; 4];
                for (j, x) in v.iter().take(4).enumerate() { s[j] = *x; }
                (s, v.len().min(4))
            }
            UniformValue::IntVec(v) => {
                let mut s = [0.0; 4];
                for (j, x) in v.iter().take(4).enumerate() { s[j] = *x as f32; }
                (s, v.len().min(4))
            }
        };
        let _ = &mut slot;
        data.push(slot);
        let suffix = &"xyzw"[..len.max(1)];
        decl.push_str(&format!("#define {name} lut_parameters.var{i}.{suffix}\n"));
    }
    (data, decl)
}
/// Ordered bind operations for one display shader.
#[derive(Clone, Debug, PartialEq)]
pub enum BindOp {
    CurveMappingBuffer(i32), CurveMappingTexture(i32),
    DummyOverlay(i32), LutTexture { slot: i32, index: usize },
    LutUniformBuffer(i32), DisplayUniformBuffer(i32), BindShader,
}
pub fn bind_plan(has_curve_mapping: bool, do_overlay_merge: bool,
                 num_luts: usize, has_lut_uniforms: bool) -> Vec<BindOp> {
    let mut ops = Vec::new();
    if has_curve_mapping {
        ops.push(BindOp::CurveMappingBuffer(1));
        ops.push(BindOp::CurveMappingTexture(2));
    }
    if !do_overlay_merge { ops.push(BindOp::DummyOverlay(1)); }
    for i in 0..num_luts {
        ops.push(BindOp::LutTexture { slot: 3 + i as i32, index: i });
    }
    if has_lut_uniforms { ops.push(BindOp::LutUniformBuffer(2)); }
    ops.push(BindOp::DisplayUniformBuffer(0));
    ops.push(BindOp::BindShader);
    ops
}
/// Shader-create-info summary (samplers, uniform buffers, defines).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderCreateInfo {
    pub defines: Vec<(String, String)>,
    pub samplers: Vec<(i32, String, String)>,
    pub uniform_buffers: Vec<(i32, String, String)>,
}
pub fn create_info(use_curve_mapping: bool, metal: bool,
                   lut_samplers: &[(u32, String)], has_lut_uniforms: bool,
                   extra_defines: &[(&str, &str)]) -> ShaderCreateInfo {
    let mut info = ShaderCreateInfo::default();
    for (k, v) in extra_defines { info.defines.push((k.to_string(), v.to_string())); }
    for name in ["texture1D", "texture2D", "texture3D"] {
        info.defines.push((name.into(), "texture".into()));
    }
    if metal { info.defines.push(("in".into(), String::new())); }
    info.defines.push(("inf".into(), "1e32".into()));
    info.samplers.push((0, "Float2D".into(), "image_texture".into()));
    info.samplers.push((1, "Float2D".into(), "overlay_texture".into()));
    info.uniform_buffers.push((0, "OCIO_GPUParameters".into(), "parameters".into()));
    if use_curve_mapping {
        info.defines.push(("USE_CURVE_MAPPING".into(), String::new()));
        info.uniform_buffers.push((1, "OCIO_GPUCurveMappingParameters".into(),
                                   "curve_mapping".into()));
        info.samplers.push((2, "Float1D".into(), "curve_mapping_texture".into()));
    }
    for (i, (dims, name)) in lut_samplers.iter().enumerate() {
        let ty = match dims { 1 => "Float1D", 3 => "Float3D", _ => "Float2D" };
        info.samplers.push((3 + i as i32, ty.into(), name.clone()));
    }
    if has_lut_uniforms {
        info.uniform_buffers.push((2, "OCIO_GPULutParameters".into(),
                                   "lut_parameters".into()));
    }
    info
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn source_processing() {
        let out = process_source(
            "uniform float x;\nif ( gamma != vec3(1., 1., 1.) ) {}".into(), "DECL\n");
        assert!(out.starts_with("DECL\n//iform float x;"));
        assert!(out.contains("all(equal(gamma"));
    }
    #[test] fn packing_and_plan() {
        let (data, decl) = pack_lut_uniforms(&[
            ("gain".into(), UniformValue::Float3([1.0, 2.0, 3.0]))]);
        assert_eq!(data[0], [1.0, 2.0, 3.0, 0.0]);
        assert!(decl.contains("#define gain lut_parameters.var0.xyz"));
        let plan = bind_plan(true, false, 2, true);
        assert_eq!(plan.last(), Some(&BindOp::BindShader));
        assert_eq!(plan.len(), 8);
    }
    #[test] fn rasterize() {
        let (lut, size) = rasterize_curve_mapping(
            &[vec![0.0, 1.0], vec![0.5, 0.5], vec![], vec![1.0, 1.0]]);
        assert_eq!(size, 2);
        assert_eq!(lut[4], 1.0);
    }
}
