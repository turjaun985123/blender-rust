//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_gpu_shader_binder.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_gpu_shader_binder.cc";
pub const ORIGINAL_LINES: u32 = 269;
pub const STATUS: &str = "written-partial: OCIO GPU shader extraction represented as descriptor data; no GPU textures created";

#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue { Unknown, Bool(bool), Int(i32), Float(f32),
    Float3([f32; 3]), FloatVec(Vec<f32>), IntVec(Vec<i32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct GpuUniform { pub name: String, pub data: UniformValue }
#[derive(Clone, Debug, PartialEq)]
pub struct LutTexture {
    pub texture_name: String, pub sampler_name: String,
    pub width: u32, pub height: u32, pub depth: u32,
    pub channels: u32, pub dimensions: u32, pub linear_filter: bool,
    pub values: Vec<f32>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuTextures {
    pub uniforms: Vec<GpuUniform>, pub luts: Vec<LutTexture> }
#[derive(Clone, Debug, Default)]
pub struct ShaderDesc {
    pub language: String, pub function_name: String, pub resource_prefix: String,
    pub shader_text: String,
    pub uniforms: Vec<GpuUniform>,
    pub textures: Vec<LutTexture>,
    pub textures_3d: Vec<LutTexture>,
}
impl ShaderDesc {
    pub fn new(function_name: &str, resource_prefix: &str) -> Self {
        Self { language: "GLSL_1_3".into(), function_name: function_name.into(),
               resource_prefix: resource_prefix.into(), ..Default::default() } }
}
pub fn add_gpu_uniform(textures: &mut GpuTextures, uniform: GpuUniform) -> bool {
    if uniform.data == UniformValue::Unknown { return false; }
    textures.uniforms.push(uniform);
    true
}
/// Validate and append a 1D/2D LUT; 1D is detected from `sampler1D <name>`
/// in the generated shader text.
pub fn add_gpu_lut_1d2d(textures: &mut GpuTextures, mut lut: LutTexture,
                         shader_text: &str) -> bool {
    if lut.texture_name.is_empty() || lut.sampler_name.is_empty()
        || lut.width == 0 || lut.height == 0 || lut.values.is_empty() {
        return false;
    }
    let sampler1d = format!("sampler1D {}", lut.sampler_name);
    lut.dimensions = if shader_text.contains(&sampler1d) { 1 } else { 2 };
    textures.luts.push(lut);
    true
}
pub fn add_gpu_lut_3d(textures: &mut GpuTextures, mut lut: LutTexture) -> bool {
    if lut.texture_name.is_empty() || lut.sampler_name.is_empty()
        || lut.width == 0 || lut.values.is_empty() {
        return false;
    }
    lut.dimensions = 3;
    lut.height = lut.width;
    lut.depth = lut.width;
    textures.luts.push(lut);
    true
}
pub fn create_gpu_textures(textures: &mut GpuTextures, desc: &ShaderDesc) -> bool {
    for uniform in &desc.uniforms {
        if !add_gpu_uniform(textures, uniform.clone()) { return false; }
    }
    for lut in &desc.textures {
        if !add_gpu_lut_1d2d(textures, lut.clone(), &desc.shader_text) {
            return false; }
    }
    for lut in &desc.textures_3d {
        if !add_gpu_lut_3d(textures, lut.clone()) { return false; }
    }
    true
}
#[derive(Clone, Debug, PartialEq)]
pub struct ConstructedShader {
    pub fragment_source: String, pub textures: GpuTextures, pub valid: bool }
/// Combine scene-linear and/or display processor shader descriptions.
pub fn construct_shader(to_scene_linear: Option<&ShaderDesc>,
                        to_display: Option<&ShaderDesc>) -> ConstructedShader {
    let mut textures = GpuTextures::default();
    let mut source = String::new();
    for desc in [to_scene_linear, to_display].into_iter().flatten() {
        if !create_gpu_textures(&mut textures, desc) {
            return ConstructedShader { fragment_source: source, textures,
                                       valid: false };
        }
        source.push_str(&desc.shader_text);
        source.push('\n');
    }
    ConstructedShader { fragment_source: source, textures, valid: true }
}
pub fn to_scene_linear_desc() -> ShaderDesc {
    ShaderDesc::new("OCIO_to_scene_linear", "to_scene") }
pub fn to_display_desc() -> ShaderDesc {
    ShaderDesc::new("OCIO_to_display", "to_display") }
/// Additional defines for the scene-linear-only shader.
pub fn scene_linear_defines() -> Vec<(&'static str, &'static str)> {
    vec![("USE_TO_SCENE_LINEAR_ONLY", "")]
}
#[cfg(test)]
mod tests { use super::*;
    fn lut(name: &str) -> LutTexture {
        LutTexture { texture_name: name.into(), sampler_name: format!("{name}_sampler"),
            width: 4, height: 1, depth: 1, channels: 3, dimensions: 2,
            linear_filter: true, values: vec![0.0; 12] } }
    #[test] fn lut_dimensions() {
        let mut textures = GpuTextures::default();
        assert!(add_gpu_lut_1d2d(&mut textures, lut("lut1"),
                                 "uniform sampler1D lut1_sampler;"));
        assert_eq!(textures.luts[0].dimensions, 1);
        assert!(!add_gpu_uniform(&mut textures,
            GpuUniform { name: "x".into(), data: UniformValue::Unknown }));
    }
    #[test] fn construct() {
        let mut desc = to_scene_linear_desc();
        desc.shader_text = "vec4 OCIO_to_scene_linear(vec4 p){return p;}".into();
        let built = construct_shader(Some(&desc), None);
        assert!(built.valid);
        assert!(built.fragment_source.contains("OCIO_to_scene_linear"));
    }
}
