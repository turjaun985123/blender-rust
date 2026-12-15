//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_gpu_shader_binder.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_gpu_shader_binder.hh";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: GPU shader objects are cache-key stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct GpuDisplayParameters {
    pub from_colorspace: String, pub view: String, pub display: String, pub look: String,
    pub has_curve_mapping: bool,
    pub scale: f32, pub exponent: f32, pub dither: f32,
    pub temperature: f32, pub tint: f32, pub opacity: f32,
    pub use_white_balance: bool, pub use_predivide: bool, pub do_overlay_merge: bool,
    pub use_hdr_buffer: bool, pub use_hdr_display: bool,
    pub use_display_emulation: bool, pub use_scope_space: bool,
}
impl Default for GpuDisplayParameters {
    fn default() -> Self { Self {
        from_colorspace: String::new(), view: String::new(), display: String::new(),
        look: String::new(), has_curve_mapping: false, scale: 1.0, exponent: 1.0,
        dither: 0.0, temperature: 6500.0, tint: 10.0, opacity: 1.0,
        use_white_balance: false, use_predivide: false, do_overlay_merge: false,
        use_hdr_buffer: false, use_hdr_display: false, use_display_emulation: false,
        use_scope_space: false } }
}
impl GpuDisplayParameters {
    /// Fields that identify a cached display shader.
    pub fn cache_key(&self) -> (String, String, String, String, bool, bool, bool, bool, bool) {
        (self.from_colorspace.clone(), self.view.clone(), self.display.clone(),
         self.look.clone(), self.has_curve_mapping, self.use_hdr_buffer,
         self.use_hdr_display, self.use_display_emulation, self.use_scope_space)
    }
}
/// Binder with two LRU caches (display + scene-linear), capacity 4 each.
#[derive(Clone, Debug, Default)]
pub struct GpuShaderBinder {
    pub display_cache: Vec<GpuDisplayParameters>,
    pub scene_linear_cache: Vec<GpuDisplayParameters>,
    pub bound: bool,
}
pub const CACHE_MAX_SIZE: usize = 4;
fn cache_get(cache: &mut Vec<GpuDisplayParameters>, p: &GpuDisplayParameters) -> bool {
    if let Some(pos) = cache.iter().position(|e| e.cache_key() == p.cache_key()) {
        let entry = cache.remove(pos);
        cache.insert(0, entry);
        true
    } else {
        while cache.len() >= CACHE_MAX_SIZE { cache.pop(); }
        cache.insert(0, p.clone());
        false
    }
}
impl GpuShaderBinder {
    pub fn new() -> Self { Self::default() }
    /// Returns true on cache hit; binds either way.
    pub fn display_bind(&mut self, p: &GpuDisplayParameters) -> bool {
        self.bound = true;
        cache_get(&mut self.display_cache, p)
    }
    pub fn to_scene_linear_bind(&mut self, from_colorspace: &str, use_predivide: bool) -> bool {
        let mut p = GpuDisplayParameters::default();
        p.from_colorspace = from_colorspace.into();
        p.use_predivide = use_predivide;
        self.bound = true;
        cache_get(&mut self.scene_linear_cache, &p)
    }
    pub fn unbind(&mut self) { self.bound = false; }
    pub fn clear_caches(&mut self) {
        self.display_cache.clear(); self.scene_linear_cache.clear(); }
}
/// Defines added when creating the GPU shader.
pub fn shader_defines(use_curve_mapping: bool, metal: bool) -> Vec<(&'static str, &'static str)> {
    let mut d = vec![("texture1D", "texture"), ("texture2D", "texture"),
                     ("texture3D", "texture"), ("inf", "1e32")];
    if metal { d.push(("in", "")); }
    if use_curve_mapping { d.push(("USE_CURVE_MAPPING", "")); }
    d
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lru_cache() {
        let mut b = GpuShaderBinder::new();
        let p = GpuDisplayParameters::default();
        assert!(!b.display_bind(&p));
        assert!(b.display_bind(&p));
        for i in 0..6 {
            let mut q = p.clone(); q.view = format!("v{i}");
            b.display_bind(&q);
        }
        assert_eq!(b.display_cache.len(), CACHE_MAX_SIZE);
        b.clear_caches();
        assert!(b.display_cache.is_empty());
    }
}
