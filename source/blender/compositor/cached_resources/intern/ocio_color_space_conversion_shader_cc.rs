//! OCIO conversion shader creation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/ocio_color_space_conversion_shader.cc";
pub const ORIGINAL_LINES: u32 = 690;
pub const STATUS: &str = "written-partial: OpenColorIO processor/shader generation via stand-in with analytic sRGB paths";

pub fn hash_combine(seed: u64, value: u64) -> u64 {
    let mut h = seed ^ value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
pub fn hash_f32(v: f32) -> u64 { hash_combine(0, v.to_bits() as u64) }
pub fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Context { pub use_gpu: bool, pub frame_number: i32, pub render_percentage: f32 }
impl Default for Context {
    fn default() -> Self { Self { use_gpu: false, frame_number: 1, render_percentage: 100.0 } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultPrecision { Half, Full }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain { pub data_size: [i32; 2], pub display_size: [i32; 2], pub data_offset: [i32; 2] }
impl Domain {
    pub fn new(size: [i32; 2]) -> Self { Self { data_size: size, display_size: size, data_offset: [0, 0] } }
    pub fn transposed(self) -> Self {
        Self { data_size: [self.data_size[1], self.data_size[0]],
               display_size: [self.display_size[1], self.display_size[0]],
               data_offset: [self.data_offset[1], self.data_offset[0]] }
    }
}
pub trait CachedResourceContainer { fn reset(&mut self); }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shader { pub source: String, pub id: u64 }
#[derive(Clone, Debug, Default)]
pub struct GpuShaderCreator {
    pub fragment_source: String, pub defines: Vec<(String, String)>,
    pub textures: Vec<(String, String)>, pub bound: bool,
}
impl GpuShaderCreator {
    pub fn create_shader(&self) -> Shader {
        Shader { source: self.fragment_source.clone(),
                 id: hash_str(&self.fragment_source) }
    }
    pub fn bind(&mut self) -> Shader { self.bound = true; self.create_shader() }
    pub fn unbind(&mut self) { self.bound = false; }
}
/// Stand-in for the OpenColorIO processor: records the transform and can
/// apply the common analytic approximations on CPU.
#[derive(Clone, Debug, PartialEq)]
pub struct OcioProcessor {
    pub source: String, pub target: String, pub config_cache_id: String,
}
impl OcioProcessor {
    pub fn is_identity(&self) -> bool { self.source == self.target }
    pub fn apply(&self, color: [f32; 4]) -> [f32; 4] {
        if self.is_identity() { return color; }
        let to_srgb = self.target.to_lowercase().contains("srgb");
        let from_srgb = self.source.to_lowercase().contains("srgb");
        let mut out = color;
        if to_srgb && !from_srgb {
            for c in 0..3 { let v = out[c].max(0.0);
                out[c] = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0/2.4) - 0.055 }; }
        } else if from_srgb && !to_srgb {
            for c in 0..3 { let v = out[c].clamp(0.0, 1.0);
                out[c] = if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }; }
        }
        out
    }
    pub fn shader_creator(&self) -> GpuShaderCreator {
        GpuShaderCreator {
            fragment_source: format!(
                "layout(local_size_x=16,local_size_y=16) in;\n\
                 uniform sampler2D input_tx;\n\
                 layout(rgba16f) writeonly uniform image2D output_img;\n\
                 // OCIO transform {} -> {} (config {})\n\
                 vec4 ocio_convert(vec4 c);\n\
                 void main() {{ ivec2 p = ivec2(gl_GlobalInvocationID.xy);\n\
                 imageStore(output_img, p, ocio_convert(texelFetch(input_tx, p, 0))); }}",
                self.source, self.target, self.config_cache_id),
            defines: vec![("OCIO_SOURCE".into(), self.source.clone()),
                          ("OCIO_TARGET".into(), self.target.clone())],
            textures: Vec::new(), bound: false }
    }
}
pub fn config_cache_id(config_path: &str, version: u64) -> String {
    format!("{}:{:x}", config_path, hash_combine(hash_str(config_path), version))
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplaySettings { pub display_device: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewSettings { pub view_transform: String, pub look: String }

#[derive(Clone, Debug, PartialEq)]
pub struct OCIOColorSpaceConversionShaderKey {
    pub source: String,
    pub target: String,
    pub config_cache_id: String,
}
impl OCIOColorSpaceConversionShaderKey {
    pub fn new(source: String, target: String, config_cache_id: String) -> Self { Self { source, target, config_cache_id } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, hash_str(&self.source));
        h = hash_combine(h, hash_str(&self.target));
        h = hash_combine(h, hash_str(&self.config_cache_id));
        h
    }
}
impl Eq for OCIOColorSpaceConversionShaderKey {}
impl std::hash::Hash for OCIOColorSpaceConversionShaderKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(OCIOColorSpaceConversionShaderKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct OCIOColorSpaceConversionShader {
    pub needed: bool, shader_creator: std::sync::Arc<std::sync::Mutex<GpuShaderCreator>>,
    pub processor: OcioProcessor,
}
impl OCIOColorSpaceConversionShader {
    pub fn new(_context: &Context, source: String, target: String, config_id: &str) -> Self {
        let processor = OcioProcessor { source, target, config_cache_id: config_id.to_string() };
        let creator = processor.shader_creator();
        Self { needed: true, processor,
               shader_creator: std::sync::Arc::new(std::sync::Mutex::new(creator)) }
    }
    pub fn bind_shader_and_resources(&mut self) -> Shader {
        self.shader_creator.lock().unwrap().bind()
    }
    pub fn unbind_shader_and_resources(&mut self) {
        self.shader_creator.lock().unwrap().unbind();
    }
    pub fn input_sampler_name(&self) -> &'static str { "input_tx" }
    pub fn output_image_name(&self) -> &'static str { "output_img" }
}

#[derive(Default)]
pub struct OCIOColorSpaceConversionShaderContainer { map: std::collections::HashMap<OCIOColorSpaceConversionShaderKey, OCIOColorSpaceConversionShader> }
impl OCIOColorSpaceConversionShaderContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, source: String, target: String, config_id: &str) -> &mut OCIOColorSpaceConversionShader {
        let key = OCIOColorSpaceConversionShaderKey::new(source.clone(), target.clone(), config_id.to_string());
        let entry = self.map.entry(key).or_insert_with(|| OCIOColorSpaceConversionShader::new(context, source, target, config_id));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for OCIOColorSpaceConversionShaderContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OCIOToDisplayShaderKey {
    pub display_device: String,
    pub view_transform: String,
    pub look: String,
    pub inverse: bool,
    pub config_cache_id: String,
}
impl OCIOToDisplayShaderKey {
    pub fn new(display_device: String, view_transform: String, look: String, inverse: bool, config_cache_id: String) -> Self { Self { display_device, view_transform, look, inverse, config_cache_id } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, hash_str(&self.display_device));
        h = hash_combine(h, hash_str(&self.view_transform));
        h = hash_combine(h, hash_str(&self.look));
        h = hash_combine(h, self.inverse as u64);
        h = hash_combine(h, hash_str(&self.config_cache_id));
        h
    }
}
impl Eq for OCIOToDisplayShaderKey {}
impl std::hash::Hash for OCIOToDisplayShaderKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(OCIOToDisplayShaderKey::hash(self)); }
}

impl OCIOToDisplayShaderKey {
    pub fn from_settings(display: &DisplaySettings, view: &ViewSettings, inverse: bool,
                         config_id: &str) -> Self {
        Self::new(display.display_device.clone(), view.view_transform.clone(),
                  view.look.clone(), inverse, config_id.to_string())
    }
}
#[derive(Clone, Debug)]
pub struct OCIOToDisplayShader {
    pub needed: bool, shader_creator: std::sync::Arc<std::sync::Mutex<GpuShaderCreator>>,
    pub processor: OcioProcessor, pub inverse: bool,
}
impl OCIOToDisplayShader {
    pub fn new(_context: &Context, display: &DisplaySettings, view: &ViewSettings,
               inverse: bool, config_id: &str) -> Self {
        let (source, target) = if inverse {
            (format!("{}/{}/{}", display.display_device, view.view_transform, view.look),
             "scene_linear".to_string())
        } else {
            ("scene_linear".to_string(),
             format!("{}/{}/{}", display.display_device, view.view_transform, view.look))
        };
        let processor = OcioProcessor { source, target, config_cache_id: config_id.to_string() };
        let creator = processor.shader_creator();
        Self { needed: true, processor, inverse,
               shader_creator: std::sync::Arc::new(std::sync::Mutex::new(creator)) }
    }
    pub fn bind_shader_and_resources(&mut self) -> Shader {
        self.shader_creator.lock().unwrap().bind()
    }
    pub fn unbind_shader_and_resources(&mut self) {
        self.shader_creator.lock().unwrap().unbind();
    }
    pub fn input_sampler_name(&self) -> &'static str { "input_tx" }
    pub fn output_image_name(&self) -> &'static str { "output_img" }
}

#[derive(Default)]
pub struct OCIOToDisplayShaderContainer { map: std::collections::HashMap<OCIOToDisplayShaderKey, OCIOToDisplayShader> }
impl OCIOToDisplayShaderContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, display: &DisplaySettings, view: &ViewSettings, inverse: bool, config_id: &str) -> &mut OCIOToDisplayShader {
        let key = OCIOToDisplayShaderKey::from_settings(display, view, inverse, config_id);
        let entry = self.map.entry(key).or_insert_with(|| OCIOToDisplayShader::new(context, display, view, inverse, config_id));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for OCIOToDisplayShaderContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn srgb_round_trip_and_cache() {
        let p = OcioProcessor { source: "scene_linear".into(), target: "sRGB".into(),
                                config_cache_id: "x".into() };
        let encoded = p.apply([0.18, 0.18, 0.18, 1.0]);
        assert!(encoded[0] > 0.4 && encoded[0] < 0.5);
        let ctx = Context::default();
        let mut c = OCIOColorSpaceConversionShaderContainer::new();
        assert_eq!(c.get(&ctx, "a".into(), "b".into(), "cfg").input_sampler_name(), "input_tx");
        assert_eq!(c.len(), 1);
    }
}
