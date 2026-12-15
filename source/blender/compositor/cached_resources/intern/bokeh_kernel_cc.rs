//! Bokeh kernel computation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/bokeh_kernel.cc";
pub const ORIGINAL_LINES: u32 = 310;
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
pub struct BokehKernelKey {
    pub size: [i32; 2],
    pub sides: i32,
    pub rotation: f32,
    pub roundness: f32,
    pub catadioptric: f32,
    pub lens_shift: f32,
}
impl BokehKernelKey {
    pub fn new(size: [i32; 2], sides: i32, rotation: f32, roundness: f32, catadioptric: f32, lens_shift: f32) -> Self { Self { size, sides, rotation, roundness, catadioptric, lens_shift } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, (self.size[0] as u64) << 32 | self.size[1] as u32 as u64);
        h = hash_combine(h, self.sides as u64);
        h = hash_combine(h, hash_f32(self.rotation));
        h = hash_combine(h, hash_f32(self.roundness));
        h = hash_combine(h, hash_f32(self.catadioptric));
        h = hash_combine(h, hash_f32(self.lens_shift));
        h
    }
}
impl Eq for BokehKernelKey {}
impl std::hash::Hash for BokehKernelKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(BokehKernelKey::hash(self)); }
}

pub fn compute_exterior_angle(sides: i32) -> f32 {
    std::f32::consts::TAU / sides.max(1) as f32
}
pub fn compute_rotation(angle: f32, sides: i32) -> f32 {
    let offset = std::f32::consts::FRAC_PI_2 - compute_exterior_angle(sides);
    angle - offset
}
pub fn get_regular_polygon_vertex_position(index: i32, exterior_angle: f32, rotation: f32)
    -> [f32; 2] {
    let angle = exterior_angle * index as f32 - rotation;
    [angle.cos(), angle.sin()]
}
pub fn closest_point_on_line(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> [f32; 2] {
    let line = [end[0] - start[0], end[1] - start[1]];
    let to_point = [point[0] - start[0], point[1] - start[1]];
    let len2 = line[0]*line[0] + line[1]*line[1];
    if len2 == 0.0 { return start; }
    let t = (to_point[0]*line[0] + to_point[1]*line[1]) / len2;
    [start[0] + line[0]*t, start[1] + line[1]*t]
}
fn length(p: [f32; 2]) -> f32 { p[0].hypot(p[1]) }
pub fn bokeh(point: [f32; 2], circumradius: f32, exterior_angle: f32, rotation: f32,
             roundness: f32, catadioptric: f32) -> f32 {
    if circumradius == 0.0 { return 0.0; }
    let angle = (point[1].atan2(point[0]) + rotation).rem_euclid(std::f32::consts::TAU);
    let vertex_index = (angle / exterior_angle) as i32;
    let v1 = get_regular_polygon_vertex_position(vertex_index, exterior_angle, rotation);
    let v2 = get_regular_polygon_vertex_position(vertex_index + 1, exterior_angle, rotation);
    let first = [v1[0] * circumradius, v1[1] * circumradius];
    let second = [v2[0] * circumradius, v2[1] * circumradius];
    let distance_to_edge = length(closest_point_on_line(point, first, second));
    let edge_round = distance_to_edge + (circumradius - distance_to_edge) * roundness;
    let distance = length(point);
    if distance > edge_round { return 0.0; }
    let hole = edge_round * catadioptric;
    if distance < hole { return 0.0; }
    if edge_round - distance < 1.0 { return edge_round - distance; }
    if catadioptric != 0.0 && distance - hole < 1.0 { return distance - hole; }
    1.0
}
pub fn spectral_bokeh(texel: [i32; 2], size: [i32; 2], exterior_angle: f32, rotation: f32,
                      roundness: f32, catadioptric: f32, lens_shift: f32) -> [f32; 4] {
    let circumradius = size[0] as f32 / 2.0;
    let point = [texel[0] as f32 + 0.5 - circumradius, texel[1] as f32 + 0.5 - circumradius];
    let min_shift = (lens_shift * circumradius).abs();
    let min = bokeh(point, circumradius - min_shift, exterior_angle, rotation, roundness, catadioptric);
    let median = bokeh(point, circumradius - min_shift / 2.0, exterior_angle, rotation,
                       roundness, catadioptric);
    let max = bokeh(point, circumradius, exterior_angle, rotation, roundness, catadioptric);
    let mut value = [min, median, max, (max + median + min) / 3.0];
    if lens_shift < 0.0 { value.swap(0, 2); }
    value
}
#[derive(Clone, Debug)]
pub struct BokehKernel { pub needed: bool, pub result: Image }
impl BokehKernel {
    pub fn new(context: &Context, size: [i32; 2], sides: i32, rotation: f32,
               roundness: f32, catadioptric: f32, lens_shift: f32) -> Self {
        let mut kernel = Self { needed: true, result: Image::new(size[0], size[1]) };
        if context.use_gpu {
            let _plan = kernel.compute_gpu(sides, rotation, roundness, catadioptric, lens_shift);
        }
        kernel.compute_cpu(sides, rotation, roundness, catadioptric, lens_shift);
        kernel
    }
    pub fn compute_gpu(&self, sides: i32, rotation: f32, _roundness: f32,
                       _catadioptric: f32, _lens_shift: f32) -> GpuDispatch {
        let _uniforms = (compute_exterior_angle(sides), compute_rotation(rotation, sides));
        dispatch_for("compositor_bokeh_image", self.result.size(), 16)
    }
    pub fn compute_cpu(&mut self, sides: i32, rotation: f32, roundness: f32,
                       catadioptric: f32, lens_shift: f32) {
        let exterior = compute_exterior_angle(sides);
        let rot = compute_rotation(rotation, sides);
        let size = self.result.size();
        for y in 0..size[1] { for x in 0..size[0] {
            let v = spectral_bokeh([x, y], size, exterior, rot, roundness, catadioptric, lens_shift);
            self.result.store(x, y, v);
        } }
    }
}

#[derive(Default)]
pub struct BokehKernelContainer { map: std::collections::HashMap<BokehKernelKey, BokehKernel> }
impl BokehKernelContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, size: [i32; 2], sides: i32, rotation: f32, roundness: f32, catadioptric: f32, lens_shift: f32) -> &mut Image {
        let key = BokehKernelKey::new(size, sides, rotation, roundness, catadioptric, lens_shift);
        let entry = self.map.entry(key).or_insert_with(|| BokehKernel::new(context, size, sides, rotation, roundness, catadioptric, lens_shift));
        entry.needed = true;
        &mut entry.result
    }
}
impl CachedResourceContainer for BokehKernelContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn center_and_corner() {
        let k = BokehKernel::new(&Context::default(), [17, 17], 6, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(k.result.load(8, 8)[3], 1.0);
        assert_eq!(k.result.load(0, 0)[3], 0.0);
    }
    #[test] fn catadioptric_hole() {
        let k = BokehKernel::new(&Context::default(), [17, 17], 0.max(3), 0.0, 1.0, 0.5, 0.0);
        assert_eq!(k.result.load(8, 8)[3], 0.0);
    }
}
