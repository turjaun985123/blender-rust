//! Keying screen interpolation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/keying_screen.cc";
pub const ORIGINAL_LINES: u32 = 297;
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
pub struct TrackingMarker {
    pub position: [f32; 2], pub disabled: bool, pub pattern_size: [i32; 2],
}
#[derive(Clone, Debug, PartialEq)]
pub struct TrackingTrack { pub offset: [f32; 2], pub markers: Vec<(i32, TrackingMarker)> }
#[derive(Clone, Debug, PartialEq)]
pub struct MovieClipInfo {
    pub name: String, pub size: [i32; 2], pub tracks: Vec<TrackingTrack>,
    pub update_count: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovieClipUser { pub frame_number: i32 }
pub fn get_movie_clip_user(frame_number: i32) -> MovieClipUser { MovieClipUser { frame_number } }
/// Mean color of each enabled marker search pattern plus its position.
pub fn compute_marker_points(clip: &MovieClipInfo, user: &MovieClipUser, image: &Image)
    -> (Vec<[f32; 2]>, Vec<[f32; 4]>) {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for track in &clip.tracks {
        let Some((_, marker)) = track.markers.iter().find(|(f, _)| *f == user.frame_number)
            else { continue };
        if marker.disabled { continue; }
        let position = [marker.position[0] + track.offset[0],
                        marker.position[1] + track.offset[1]];
        if position[0] < 0.0 || position[0] > 1.0 || position[1] < 0.0 || position[1] > 1.0 {
            continue;
        }
        let center = [position[0] * clip.size[0] as f32, position[1] * clip.size[1] as f32];
        let half = [marker.pattern_size[0] / 2, marker.pattern_size[1] / 2];
        let mut mean = [0.0f32; 4]; let mut count = 0.0f32;
        for y in (center[1] as i32 - half[1])..=(center[1] as i32 + half[1]) {
            for x in (center[0] as i32 - half[0])..=(center[0] as i32 + half[0]) {
                let px = image.load(x, y);
                for c in 0..4 { mean[c] += px[c]; }
                count += 1.0;
            }
        }
        if count > 0.0 { for c in 0..4 { mean[c] /= count; } }
        positions.push(position);
        colors.push(mean);
    }
    (positions, colors)
}
fn interpolate(size: [i32; 2], smoothness: f32, positions: &[[f32; 2]],
               colors: &[[f32; 4]]) -> Image {
    let mut result = Image::new(size[0], size[1]);
    if positions.is_empty() { return result; }
    let power = 2.0 / smoothness.max(0.01);
    for y in 0..size[1] { for x in 0..size[0] {
        let uv = [(x as f32 + 0.5) / size[0].max(1) as f32,
                  (y as f32 + 0.5) / size[1].max(1) as f32];
        let mut acc = [0.0f32; 4]; let mut wsum = 0.0f32;
        for (pos, color) in positions.iter().zip(colors) {
            let d2 = (uv[0]-pos[0]).powi(2) + (uv[1]-pos[1]).powi(2);
            let w = 1.0 / (d2 + 1e-6).powf(power / 2.0);
            for c in 0..4 { acc[c] += color[c] * w; }
            wsum += w;
        }
        if wsum > 0.0 { for c in 0..4 { acc[c] /= wsum; } }
        result.store(x, y, acc);
    } }
    result
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingScreenKey {
    pub frame: i32,
    pub smoothness: f32,
    pub pixel_size: [f32; 2],
}
impl KeyingScreenKey {
    pub fn new(frame: i32, smoothness: f32, pixel_size: [f32; 2]) -> Self { Self { frame, smoothness, pixel_size } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.frame as u64);
        h = hash_combine(h, hash_f32(self.smoothness));
        h = hash_combine(h, hash_f32(self.pixel_size[0]));
        h = hash_combine(h, hash_f32(self.pixel_size[1]));
        h
    }
}
impl Eq for KeyingScreenKey {}
impl std::hash::Hash for KeyingScreenKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(KeyingScreenKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct KeyingScreen { pub needed: bool, pub result: Image }
impl KeyingScreen {
    pub fn new(context: &Context, clip: &MovieClipInfo, image: &Image,
               smoothness: f32, pixel_size: [f32; 2]) -> Self {
        let user = get_movie_clip_user(context.frame_number);
        let (positions, colors) = compute_marker_points(clip, &user, image);
        let size = [(1.0 / pixel_size[0].max(1e-6)).round() as i32,
                    (1.0 / pixel_size[1].max(1e-6)).round() as i32];
        let mut screen = Self { needed: true, result: Image::new(size[0].max(1), size[1].max(1)) };
        if positions.is_empty() { return screen; }
        if context.use_gpu {
            let _plan = screen.compute_gpu(smoothness, &positions, &colors);
        }
        screen.compute_cpu(smoothness, &positions, &colors);
        screen
    }
    pub fn compute_gpu(&self, _smoothness: f32, _positions: &[[f32; 2]],
                       _colors: &[[f32; 4]]) -> GpuDispatch {
        dispatch_for("compositor_keying_screen", self.result.size(), 16)
    }
    pub fn compute_cpu(&mut self, smoothness: f32, positions: &[[f32; 2]],
                       colors: &[[f32; 4]]) {
        self.result = interpolate(self.result.size(), smoothness, positions, colors);
    }
}

#[derive(Default)]
pub struct KeyingScreenContainer {
    map: std::collections::HashMap<String, std::collections::HashMap<KeyingScreenKey, KeyingScreen>>,
    update_counts: std::collections::HashMap<String, u64>,
}
impl KeyingScreenContainer {
    pub fn new() -> Self { Self::default() }
    pub fn note_update(&mut self, name: &str) {
        *self.update_counts.entry(name.to_string()).or_insert(0) += 1;
        self.map.remove(name);
    }
    pub fn update_count(&self, name: &str) -> u64 {
        self.update_counts.get(name).copied().unwrap_or(0)
    }
    pub fn get(&mut self, context: &Context, clip: &MovieClipInfo, image: &Image, smoothness: f32, pixel_size: [f32; 2]) -> &mut KeyingScreen {
        let name = clip.name.clone();
        let key = KeyingScreenKey::new(context.frame_number, smoothness, pixel_size);
        let entry = self.map.entry(name).or_default().entry(key)
            .or_insert_with(|| KeyingScreen::new(context, clip, image, smoothness, pixel_size));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for KeyingScreenContainer {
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
    #[test] fn marker_mean_and_fill() {
        let clip = MovieClipInfo { name: "c".into(), size: [4, 4], update_count: 0,
            tracks: vec![TrackingTrack { offset: [0.0, 0.0], markers: vec![(1,
                TrackingMarker { position: [0.5, 0.5], disabled: false,
                                 pattern_size: [2, 2] })]}]};
        let image = Image::from_pixels(4, 4, vec![[0.0, 1.0, 0.0, 1.0]; 16]);
        let ctx = Context::default();
        let screen = KeyingScreen::new(&ctx, &clip, &image, 1.0, [0.25, 0.25]);
        assert!((screen.result.load(0, 0)[1] - 1.0).abs() < 1e-4);
    }
}
