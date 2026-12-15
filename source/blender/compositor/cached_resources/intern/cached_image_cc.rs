//! Cached image loading and metadata.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/cached_image.cc";
pub const ORIGINAL_LINES: u32 = 518;
pub const STATUS: &str = "written-partial: GPU dispatch as plan; external Blender data via stand-in inputs";

#[derive(Clone, Debug, PartialEq)]
pub struct Image { pub width: i32, pub height: i32, pub pixels: Vec<[f32; 4]> }
impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width: width.max(0), height: height.max(0), pixels: vec![[0.0; 4]; n] }
    }
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<[f32; 4]>) -> Self {
        let mut img = Self::new(width, height);
        for (dst, src) in img.pixels.iter_mut().zip(pixels) { *dst = src; }
        img
    }
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { [0.0; 4] }
        else { self.pixels[self.index(x, y)] }
    }
    pub fn load_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        self.load(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
    }
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let i = self.index(x, y); self.pixels[i] = value;
        }
    }
    pub fn transposed(&self) -> Image {
        let mut out = Image::new(self.height, self.width);
        for y in 0..self.height { for x in 0..self.width { out.store(y, x, self.load(x, y)); } }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuDispatch { pub shader: &'static str, pub groups: [u32; 3] }
pub fn dispatch_for(shader: &'static str, size: [i32; 2], group: i32) -> GpuDispatch {
    let g = group.max(1);
    GpuDispatch { shader, groups: [((size[0].max(0) + g - 1) / g) as u32,
        ((size[1].max(0) + g - 1) / g) as u32, 1] }
}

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
pub struct RenderPassInfo {
    pub name: String, pub channels: i32, pub is_float: bool,
    pub cryptomatte_layer: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLayerInfo { pub name: String, pub passes: Vec<RenderPassInfo> }
#[derive(Clone, Debug, PartialEq)]
pub struct ImageInfo {
    pub name: String, pub size: [i32; 2], pub layers: Vec<RenderLayerInfo>,
    pub views: Vec<String>, pub frame: i32, pub update_count: u64,
    pub stamp: Vec<(String, String)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageUser { pub layer: i32, pub pass: i32, pub view: i32, pub frame: i32 }
#[derive(Clone, Debug, Default)]
pub struct StampCallbackData { pub entries: Vec<(String, String)> }
impl StampCallbackData {
    pub fn add(&mut self, key: &str, value: &str) {
        self.entries.push((key.to_string(), value.to_string()));
    }
}
pub fn get_render_layer<'a>(image: &'a ImageInfo, user: &ImageUser) -> Option<&'a RenderLayerInfo> {
    image.layers.get(user.layer.max(0) as usize)
}
pub fn get_pass_index(layer: &RenderLayerInfo, pass_name: &str) -> Option<usize> {
    layer.passes.iter().position(|p| p.name == pass_name)
}
pub fn get_render_pass<'a>(image: &'a ImageInfo, user: &ImageUser, pass_name: &str)
    -> Option<&'a RenderPassInfo> {
    let layer = get_render_layer(image, user)?;
    layer.passes.get(get_pass_index(layer, pass_name)?)
}
pub fn get_view_index(image: &ImageInfo, view_name: &str) -> Option<usize> {
    if view_name.is_empty() { Some(0) } else { image.views.iter().position(|v| v == view_name) }
}
pub fn compute_image_user_for_pass(image: &ImageInfo, layer_index: i32, pass_name: &str,
                                   view_name: &str, frame: i32) -> Option<ImageUser> {
    let layer = image.layers.get(layer_index.max(0) as usize)?;
    Some(ImageUser { layer: layer_index, pass: get_pass_index(layer, pass_name)? as i32,
                     view: get_view_index(image, view_name)? as i32, frame })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType { Color, Float, Float4, Vector }
pub fn get_pass_type(pass: &RenderPassInfo) -> PassType {
    match pass.channels { 1 => PassType::Float, 3 => PassType::Vector,
                          4 if pass.is_float => PassType::Float4, _ => PassType::Color }
}
pub fn float_type(pass: &RenderPassInfo) -> bool { pass.is_float }
/// Convert a raw buffer (1/3/4 channels, optionally byte-encoded) to linear
/// RGBA floats.
pub fn compute_linear_buffer(raw: &[f32], size: [i32; 2], pass: &RenderPassInfo,
                             srgb_encoded: bool) -> Image {
    let mut out = Image::new(size[0], size[1]);
    let ch = pass.channels.max(1) as usize;
    for i in 0..out.pixels.len() {
        let base = i * ch;
        let get = |c: usize| raw.get(base + c).copied().unwrap_or(0.0);
        let mut px = match ch { 1 => [get(0), get(0), get(0), 1.0],
                                3 => [get(0), get(1), get(2), 1.0],
                                _ => [get(0), get(1), get(2), get(3)] };
        if srgb_encoded {
            for c in 0..3 {
                let v = px[c].clamp(0.0, 1.0);
                px[c] = if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            }
        }
        out.pixels[i] = px;
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct CachedImageKey {
    pub layer_index: i32,
    pub pass_name: String,
    pub view_name: String,
    pub frame: i32,
}
impl CachedImageKey {
    pub fn new(layer_index: i32, pass_name: String, view_name: String, frame: i32) -> Self { Self { layer_index, pass_name, view_name, frame } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.layer_index as u64);
        h = hash_combine(h, hash_str(&self.pass_name));
        h = hash_combine(h, hash_str(&self.view_name));
        h = hash_combine(h, self.frame as u64);
        h
    }
}
impl Eq for CachedImageKey {}
impl std::hash::Hash for CachedImageKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(CachedImageKey::hash(self)); }
}

#[derive(Clone, Debug, Default)]
pub struct MetaData { pub entries: Vec<(String, String)> }
impl MetaData {
    pub fn set(&mut self, key: &str, value: &str) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.0 == key) { e.1 = value.to_string(); }
        else { self.entries.push((key.to_string(), value.to_string())); }
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.iter().find(|e| e.0 == key).map(|e| e.1.as_str())
    }
}
#[derive(Clone, Debug)]
pub struct CachedImage {
    pub needed: bool, pub result: Image, pub meta_data: MetaData,
    pub texture_id: Option<u64>, pub pass_type: PassType,
}
impl CachedImage {
    pub fn new(context: &Context, image: &ImageInfo, user: &ImageUser, pass_name: &str,
               raw: &[f32], srgb_encoded: bool) -> Self {
        let pass = get_render_pass(image, user, pass_name).cloned()
            .unwrap_or(RenderPassInfo { name: pass_name.to_string(), channels: 4,
                                        is_float: true, cryptomatte_layer: None });
        let result = compute_linear_buffer(raw, image.size, &pass, srgb_encoded);
        let mut cached = Self { needed: true, result, meta_data: MetaData::default(),
            texture_id: context.use_gpu.then_some(1), pass_type: get_pass_type(&pass) };
        cached.populate_cryptomatte_meta_data(&pass);
        cached.populate_meta_data(image);
        cached
    }
    pub fn populate_cryptomatte_meta_data(&mut self, pass: &RenderPassInfo) {
        if let Some(layer) = &pass.cryptomatte_layer {
            self.meta_data.set("cryptomatte_layer", layer);
            self.meta_data.set("cryptomatte_hash", &format!("{:08x}", hash_str(layer) as u32));
        }
    }
    pub fn populate_meta_data(&mut self, image: &ImageInfo) {
        let mut stamp = StampCallbackData::default();
        for (k, v) in &image.stamp { stamp.add(k, v); }
        for (k, v) in stamp.entries { self.meta_data.set(&k, &v); }
        self.meta_data.set("frame", &image.frame.to_string());
    }
}

#[derive(Default)]
pub struct CachedImageContainer {
    map: std::collections::HashMap<String, std::collections::HashMap<CachedImageKey, CachedImage>>,
    update_counts: std::collections::HashMap<String, u64>,
}
impl CachedImageContainer {
    pub fn new() -> Self { Self::default() }
    pub fn note_update(&mut self, name: &str) {
        *self.update_counts.entry(name.to_string()).or_insert(0) += 1;
        self.map.remove(name);
    }
    pub fn update_count(&self, name: &str) -> u64 {
        self.update_counts.get(name).copied().unwrap_or(0)
    }
    pub fn get(&mut self, context: &Context, image: &ImageInfo, user: &ImageUser, pass_name: &str, view_name: &str, raw: &[f32], srgb_encoded: bool) -> &mut CachedImage {
        let name = image.name.clone();
        let key = CachedImageKey::new(user.layer, pass_name.to_string(), view_name.to_string(), user.frame);
        let entry = self.map.entry(name).or_default().entry(key)
            .or_insert_with(|| CachedImage::new(context, image, user, pass_name, raw, srgb_encoded));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for CachedImageContainer {
    fn reset(&mut self) {
        for inner in self.map.values_mut() {
            inner.retain(|_, v| v.needed);
            for v in inner.values_mut() { v.needed = false; }
        }
        self.map.retain(|_, inner| !inner.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn image() -> ImageInfo {
        ImageInfo { name: "render".into(), size: [2, 1], frame: 3, update_count: 0,
            views: vec!["".into()], stamp: vec![("Scene".into(), "S".into())],
            layers: vec![RenderLayerInfo { name: "ViewLayer".into(), passes: vec![
                RenderPassInfo { name: "Combined".into(), channels: 4, is_float: true,
                                 cryptomatte_layer: None },
                RenderPassInfo { name: "Depth".into(), channels: 1, is_float: true,
                                 cryptomatte_layer: None }]}]}
    }
    #[test] fn pass_lookup_and_buffer() {
        let img = image();
        let user = compute_image_user_for_pass(&img, 0, "Depth", "", 3).unwrap();
        assert_eq!(user.pass, 1);
        let cached = CachedImage::new(&Context::default(), &img, &user, "Depth",
                                      &[0.25, 0.75], false);
        assert_eq!(cached.result.load(1, 0), [0.75, 0.75, 0.75, 1.0]);
        assert_eq!(cached.meta_data.get("Scene"), Some("S"));
    }
}
