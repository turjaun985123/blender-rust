//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/gpu_shader_binder_internal.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/gpu_shader_binder_internal.hh";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written-partial: GPU handles are opaque IDs";

pub mod texture_slot {
    pub const IMAGE: i32 = 0;
    pub const OVERLAY: i32 = 1;
    pub const CURVE_MAPPING: i32 = 2;
    pub const LUTS_OFFSET: i32 = 3;
}
pub mod uniform_buffer_slot {
    pub const DISPLAY: i32 = 0;
    pub const CURVE_MAPPING: i32 = 1;
    pub const LUTS: i32 = 2;
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuLutTexture { pub texture_id: u64, pub sampler_name: String,
    pub width: u32, pub height: u32, pub depth: u32 }
#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue { Bool(bool), Int(i32), Float(f32), Float3([f32; 3]),
    FloatVec(Vec<f32>), IntVec(Vec<i32>) }
impl UniformValue {
    pub fn vec_len(&self) -> usize {
        match self {
            UniformValue::Float3(_) => 3,
            UniformValue::FloatVec(v) => v.len(),
            UniformValue::IntVec(v) => v.len(),
            _ => 1,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GpuUniform { pub name: String, pub data: UniformValue }
#[derive(Clone, Debug, Default)]
pub struct GpuTextures {
    pub luts: Vec<GpuLutTexture>,
    pub dummy: Option<u64>,
    pub uniforms: Vec<GpuUniform>,
    pub uniforms_buffer: Option<u64>,
}
impl GpuTextures {
    pub fn initialize_common(&mut self) -> bool {
        self.dummy = Some(0xD001);
        self.luts.clear();
        self.uniforms.clear();
        self.dummy.is_some()
    }
}
#[derive(Clone, Debug, Default)]
pub struct GpuCurveMapping {
    pub lut_size: i32, pub lut: Vec<f32>,
    pub buffer: Option<u64>, pub texture: Option<u64>, pub cache_id: usize,
}
impl GpuCurveMapping {
    pub fn initialize_common(&mut self, use_curve_mapping: bool) -> bool {
        if !use_curve_mapping { return true; }
        if self.lut_size <= 0 { return false; }
        self.texture = Some(0xC02E);
        self.buffer = Some(0xC02F);
        true
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayShaderKey {
    pub from_colorspace: String, pub view: String, pub display: String,
    pub look: String, pub use_curve_mapping: bool, pub use_hdr_buffer: bool,
    pub use_hdr_display: bool, pub use_display_emulation: bool,
    pub use_scope_space: bool,
}
#[derive(Clone, Debug, Default)]
pub struct GpuDisplayShader {
    pub key: DisplayShaderKey,
    pub is_valid: bool,
    pub shader_id: Option<u64>,
    pub parameters_buffer: Option<u64>,
    pub textures: GpuTextures,
    pub curve_mapping: GpuCurveMapping,
}
impl GpuDisplayShader {
    pub fn matches(&self, key: &DisplayShaderKey) -> bool { &self.key == key }
    pub fn initialize_common(&mut self) -> bool {
        self.textures.initialize_common()
            && self.curve_mapping.initialize_common(self.key.use_curve_mapping)
    }
}
/// LRU cache of at most 4 display shaders, most-recently-used first.
#[derive(Clone, Debug, Default)]
pub struct GpuShaderCache { pub entries: Vec<GpuDisplayShader> }
impl GpuShaderCache {
    pub const MAX_SIZE: usize = 4;
    pub fn get(&mut self, key: &DisplayShaderKey) -> Option<&mut GpuDisplayShader> {
        let pos = self.entries.iter().position(|e| e.matches(key))?;
        let entry = self.entries.remove(pos);
        self.entries.insert(0, entry);
        self.entries.first_mut()
    }
    pub fn create_default(&mut self) -> &mut GpuDisplayShader {
        while self.entries.len() >= Self::MAX_SIZE { self.entries.pop(); }
        self.entries.insert(0, GpuDisplayShader::default());
        self.entries.first_mut().unwrap()
    }
    pub fn clear(&mut self) { self.entries.clear(); }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn slots_and_cache() {
        assert_eq!(texture_slot::LUTS_OFFSET, 3);
        assert_eq!(uniform_buffer_slot::LUTS, 2);
        let mut cache = GpuShaderCache::default();
        for i in 0..6 {
            let s = cache.create_default();
            s.key.view = format!("v{i}");
        }
        assert_eq!(cache.len(), 4);
        let key = DisplayShaderKey { view: "v3".into(), ..Default::default() };
        assert!(cache.get(&key).is_some());
        assert_eq!(cache.entries[0].key.view, "v3");
    }
}
