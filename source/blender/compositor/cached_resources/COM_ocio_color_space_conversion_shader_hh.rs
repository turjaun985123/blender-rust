//! OCIO color-space conversion shader resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_ocio_color_space_conversion_shader.hh";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: OCIO shader generation replaced by descriptor stand-ins";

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
pub struct Shader { pub source: String, pub input_sampler: String, pub output_image: String }
#[derive(Clone, Debug, Default)]
pub struct GpuShaderCreator {
    pub fragment_source: String, pub defines: Vec<(String, String)>, pub bound: bool,
}
impl GpuShaderCreator {
    pub fn create_shader(&self) -> Shader {
        Shader { source: self.fragment_source.clone(),
                 input_sampler: "input_tx".to_string(), output_image: "output_img".to_string() }
    }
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
    pub needed: bool, shader_creator: std::sync::Arc<GpuShaderCreator>,
    pub source: String, pub target: String,
}
impl OCIOColorSpaceConversionShader {
    pub fn new(_context: &Context, source: String, target: String) -> Self {
        let creator = GpuShaderCreator {
            fragment_source: format!("// convert {source} -> {target}\nvec4 ocio_convert(vec4 c) {{ return c; }}"),
            defines: vec![("SOURCE".into(), source.clone()), ("TARGET".into(), target.clone())],
            bound: false };
        Self { needed: true, shader_creator: std::sync::Arc::new(creator), source, target }
    }
    pub fn bind_shader_and_resources(&mut self) -> Shader { self.shader_creator.create_shader() }
    pub fn unbind_shader_and_resources(&mut self) {}
    pub fn input_sampler_name(&self) -> &'static str { "input_tx" }
    pub fn output_image_name(&self) -> &'static str { "output_img" }
}

#[derive(Default)]
pub struct OCIOColorSpaceConversionShaderContainer { map: std::collections::HashMap<OCIOColorSpaceConversionShaderKey, OCIOColorSpaceConversionShader> }
impl OCIOColorSpaceConversionShaderContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, source: String, target: String, config_cache_id: &str) -> &mut OCIOColorSpaceConversionShader {
        let key = OCIOColorSpaceConversionShaderKey::new(source.clone(), target.clone(), config_cache_id.to_string());
        let entry = self.map.entry(key).or_insert_with(|| OCIOColorSpaceConversionShader::new(context, source, target));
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
                         config_cache_id: &str) -> Self {
        Self::new(display.display_device.clone(), view.view_transform.clone(),
                  view.look.clone(), inverse, config_cache_id.to_string())
    }
}
#[derive(Clone, Debug)]
pub struct OCIOToDisplayShader {
    pub needed: bool, shader_creator: std::sync::Arc<GpuShaderCreator>, pub inverse: bool,
}
impl OCIOToDisplayShader {
    pub fn new(_context: &Context, display: &DisplaySettings, view: &ViewSettings,
               inverse: bool) -> Self {
        let creator = GpuShaderCreator {
            fragment_source: format!("// to display {} {} {} inverse={}",
                display.display_device, view.view_transform, view.look, inverse),
            defines: Vec::new(), bound: false };
        Self { needed: true, shader_creator: std::sync::Arc::new(creator), inverse }
    }
    pub fn bind_shader_and_resources(&mut self) -> Shader { self.shader_creator.create_shader() }
    pub fn unbind_shader_and_resources(&mut self) {}
    pub fn input_sampler_name(&self) -> &'static str { "input_tx" }
    pub fn output_image_name(&self) -> &'static str { "output_img" }
}

#[derive(Default)]
pub struct OCIOToDisplayShaderContainer { map: std::collections::HashMap<OCIOToDisplayShaderKey, OCIOToDisplayShader> }
impl OCIOToDisplayShaderContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, display: &DisplaySettings, view: &ViewSettings, inverse: bool, config_cache_id: &str) -> &mut OCIOToDisplayShader {
        let key = OCIOToDisplayShaderKey::from_settings(display, view, inverse, config_cache_id);
        let entry = self.map.entry(key).or_insert_with(|| OCIOToDisplayShader::new(context, display, view, inverse));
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
    #[test] fn conversion_shader_cached() {
        let ctx = Context::default();
        let mut c = OCIOColorSpaceConversionShaderContainer::new();
        let s = c.get(&ctx, "Linear".into(), "sRGB".into(), "cfg1");
        assert_eq!(s.input_sampler_name(), "input_tx");
        assert_eq!(c.len(), 1);
    }
}
