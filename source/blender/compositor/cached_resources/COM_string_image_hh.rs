//! String image resource declaration.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/COM_string_image.hh";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: declarations with CPU stand-in compute; GPU/external data sources omitted";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HorizontalAlignment { Left = 0, Center = 1, Right = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VerticalAlignment { Top = 0, TopBaseline = 1, Middle = 2, BottomBaseline = 3, Bottom = 4 }

#[derive(Clone, Debug, PartialEq)]
pub struct StringImageKey {
    pub string: String,
    pub font_id: u64,
    pub size: f32,
    pub horizontal_alignment: HorizontalAlignment,
    pub vertical_alignment: VerticalAlignment,
    pub wrap_width: Option<i32>,
}
impl StringImageKey {
    pub fn new(string: String, font_id: u64, size: f32, horizontal_alignment: HorizontalAlignment, vertical_alignment: VerticalAlignment, wrap_width: Option<i32>) -> Self { Self { string, font_id, size, horizontal_alignment, vertical_alignment, wrap_width } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, hash_str(&self.string));
        h = hash_combine(h, self.font_id);
        h = hash_combine(h, hash_f32(self.size));
        h = hash_combine(h, self.horizontal_alignment as u64);
        h = hash_combine(h, self.vertical_alignment as u64);
        h = hash_combine(h, self.wrap_width.map(|w| w as u64).unwrap_or(u64::MAX));
        h
    }
}
impl Eq for StringImageKey {}
impl std::hash::Hash for StringImageKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(StringImageKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct StringImage { pub needed: bool, pub result: Image, pub lines: Vec<String> }
impl StringImage {
    pub fn wrap(string: &str, wrap_width: Option<i32>, char_width: f32) -> Vec<String> {
        let Some(width) = wrap_width else { return string.lines().map(str::to_string).collect() };
        let max_chars = ((width as f32 / char_width.max(1.0)).floor() as usize).max(1);
        let mut lines = Vec::new();
        for paragraph in string.lines() {
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                if !line.is_empty() && line.len() + 1 + word.len() > max_chars {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() { line.push(' '); }
                line.push_str(word);
            }
            lines.push(line);
        }
        if lines.is_empty() { lines.push(String::new()); }
        lines
    }
    pub fn new(_context: &Context, string: &str, _font_id: u64, size: f32,
               horizontal: HorizontalAlignment, vertical: VerticalAlignment,
               wrap_width: Option<i32>) -> Self {
        let char_w = (size * 0.6).max(1.0);
        let line_h = (size * 1.2).max(1.0);
        let lines = Self::wrap(string, wrap_width, char_w);
        let width = lines.iter().map(|l| (l.len() as f32 * char_w).ceil() as i32)
            .max().unwrap_or(0).max(1);
        let height = ((lines.len() as f32 * line_h).ceil() as i32).max(1);
        let mut result = Image::new(width, height);
        // Block-glyph raster stand-in: ink where a glyph cell is non-space.
        for (li, line) in lines.iter().enumerate() {
            let line_w = line.len() as f32 * char_w;
            let x_off = match horizontal { HorizontalAlignment::Left => 0.0,
                HorizontalAlignment::Center => (width as f32 - line_w) / 2.0,
                HorizontalAlignment::Right => width as f32 - line_w };
            let y_base = match vertical {
                VerticalAlignment::Top | VerticalAlignment::TopBaseline => li as f32 * line_h,
                VerticalAlignment::Middle => (height as f32 - lines.len() as f32 * line_h) / 2.0
                    + li as f32 * line_h,
                VerticalAlignment::BottomBaseline | VerticalAlignment::Bottom =>
                    height as f32 - (lines.len() - li) as f32 * line_h,
            };
            for (ci, ch) in line.chars().enumerate() {
                if ch.is_whitespace() { continue; }
                let gx = (x_off + ci as f32 * char_w) as i32;
                let gy = y_base as i32;
                for y in gy..(gy + line_h as i32).min(height) {
                    for x in gx..(gx + char_w as i32).min(width) {
                        if x >= 0 && y >= 0 { result.store(x, y, [1.0, 1.0, 1.0, 1.0]); }
                    }
                }
            }
        }
        Self { needed: true, result, lines }
    }
}

#[derive(Default)]
pub struct StringImageContainer { map: std::collections::HashMap<StringImageKey, StringImage> }
impl StringImageContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, string: &str, font_id: u64, size: f32, horizontal: HorizontalAlignment, vertical: VerticalAlignment, wrap_width: Option<i32>) -> &mut Image {
        let key = StringImageKey::new(string.to_string(), font_id, size, horizontal, vertical, wrap_width);
        let entry = self.map.entry(key).or_insert_with(|| StringImage::new(context, string, font_id, size, horizontal, vertical, wrap_width));
        entry.needed = true;
        &mut entry.result
    }
}
impl CachedResourceContainer for StringImageContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wrapping() {
        let lines = StringImage::wrap("one two three", Some(30), 6.0);
        assert!(lines.len() >= 2);
    }
}
