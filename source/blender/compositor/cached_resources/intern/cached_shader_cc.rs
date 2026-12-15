//! Cached shader creation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/cached_shader.cc";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written-partial: GPU dispatch as plan; external Blender data via stand-in inputs";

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

#[derive(Clone, Debug, PartialEq)]
pub struct CachedShaderKey {
    pub info_name: String,
    pub precision: ResultPrecision,
}
impl CachedShaderKey {
    pub fn new(info_name: String, precision: ResultPrecision) -> Self { Self { info_name, precision } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, hash_str(&self.info_name));
        h = hash_combine(h, self.precision as u64);
        h
    }
}
impl Eq for CachedShaderKey {}
impl std::hash::Hash for CachedShaderKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(CachedShaderKey::hash(self)); }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shader { pub info_name: String, pub precision: ResultPrecision, pub id: u64 }
pub fn create_shader(info_name: &str, precision: ResultPrecision) -> Option<Shader> {
    if info_name.is_empty() { return None; }
    Some(Shader { info_name: info_name.to_string(), precision,
                  id: hash_combine(hash_str(info_name), precision as u64) })
}
#[derive(Clone, Debug)]
pub struct CachedShader { pub needed: bool, shader: Option<Shader> }
impl CachedShader {
    pub fn new(info_name: &str, precision: ResultPrecision) -> Self {
        Self { needed: true, shader: create_shader(info_name, precision) }
    }
    pub fn shader(&self) -> Option<&Shader> { self.shader.as_ref() }
}
impl Drop for CachedShader {
    fn drop(&mut self) { self.shader = None; }
}

#[derive(Default)]
pub struct CachedShaderContainer { map: std::collections::HashMap<CachedShaderKey, CachedShader> }
impl CachedShaderContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, info_name: &str, precision: ResultPrecision) -> Option<&Shader> {
        let key = CachedShaderKey::new(info_name.to_string(), precision);
        let entry = self.map.entry(key).or_insert_with(|| CachedShader::new(info_name, precision));
        entry.needed = true;
        entry.shader()
    }
}
impl CachedResourceContainer for CachedShaderContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reset_drops_unused() {
        let mut c = CachedShaderContainer::new();
        assert!(c.get("blur", ResultPrecision::Full).is_some());
        c.reset(); assert_eq!(c.len(), 1);
        c.reset(); assert_eq!(c.len(), 0);
        assert!(c.get("", ResultPrecision::Full).is_none());
    }
}
