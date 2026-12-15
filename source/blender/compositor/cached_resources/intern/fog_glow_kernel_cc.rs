//! Fog glow frequency-domain kernel.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/cached_resources/intern/fog_glow_kernel.cc";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: FFTW replaced by direct DFT (same r2c layout)";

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
pub struct FogGlowKernelKey {
    pub kernel_size: i32,
    pub spatial_size: [i32; 2],
    pub field_of_view: f32,
}
impl FogGlowKernelKey {
    pub fn new(kernel_size: i32, spatial_size: [i32; 2], field_of_view: f32) -> Self { Self { kernel_size, spatial_size, field_of_view } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.kernel_size as u64);
        h = hash_combine(h, (self.spatial_size[0] as u64) << 32 | self.spatial_size[1] as u32 as u64);
        h = hash_combine(h, hash_f32(self.field_of_view));
        h
    }
}
impl Eq for FogGlowKernelKey {}
impl std::hash::Hash for FogGlowKernelKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(FogGlowKernelKey::hash(self)); }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex32 { pub re: f32, pub im: f32 }
impl Complex32 {
    pub fn new(re: f32, im: f32) -> Self { Self { re, im } }
    pub fn magnitude(self) -> f32 { self.re.hypot(self.im) }
}
impl std::ops::Add for Complex32 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.re + o.re, self.im + o.im) } }
impl std::ops::Mul for Complex32 { type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self::new(self.re*o.re - self.im*o.im, self.re*o.im + self.im*o.re) } }
pub fn compute_fog_glow_kernel_value(texel: [i32; 2], field_of_view_per_pixel_degrees: f32) -> f32 {
    let theta = (texel[0] as f32).hypot(texel[1] as f32) * field_of_view_per_pixel_degrees;
    let f0 = 2.61e6 * (-(theta / 0.02).powi(2)).exp();
    let f1 = 20.91 / (theta + 0.02).powi(3);
    let f2 = 72.37 / (theta + 0.02).powi(2);
    0.384 * f0 + 0.478 * f1 + 0.138 * f2
}
fn dft_1d(input: &[Complex32], inverse: bool) -> Vec<Complex32> {
    let n = input.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    (0..n).map(|k| {
        let mut sum = Complex32::default();
        for (i, &v) in input.iter().enumerate() {
            let angle = sign * std::f32::consts::TAU * (k * i) as f32 / n.max(1) as f32;
            sum = sum + v * Complex32::new(angle.cos(), angle.sin());
        }
        if inverse && n > 0 { sum = Complex32::new(sum.re / n as f32, sum.im / n as f32); }
        sum
    }).collect()
}
/// Real-to-complex 2D DFT keeping the non-redundant half, as FFTW r2c does.
pub fn dft_r2c_2d(spatial: &[f32], size: [i32; 2]) -> Vec<Complex32> {
    let (w, h) = (size[0].max(0) as usize, size[1].max(0) as usize);
    let mut rows: Vec<Vec<Complex32>> = Vec::with_capacity(h);
    for y in 0..h {
        let row: Vec<Complex32> = (0..w)
            .map(|x| Complex32::new(spatial.get(y * w + x).copied().unwrap_or(0.0), 0.0)).collect();
        rows.push(dft_1d(&row, false));
    }
    let half = w / 2 + 1;
    let mut out = vec![Complex32::default(); half * h];
    for x in 0..half {
        let column: Vec<Complex32> = (0..h).map(|y| rows[y][x]).collect();
        let transformed = dft_1d(&column, false);
        for y in 0..h { out[y * half + x] = transformed[y]; }
    }
    out
}
#[derive(Clone, Debug)]
pub struct FogGlowKernel {
    pub needed: bool, frequencies: Vec<Complex32>, normalization_factor: f32,
    pub frequency_size: [i32; 2],
}
impl FogGlowKernel {
    pub fn new(kernel_size: i32, spatial_size: [i32; 2], field_of_view_radians: f32) -> Self {
        let (w, h) = (spatial_size[0].max(1), spatial_size[1].max(1));
        let mut spatial = vec![0.0f32; (w * h) as usize];
        let mut sum = 0.0f64;
        let fov_per_pixel_degrees =
            (field_of_view_radians / kernel_size.max(1) as f32).to_degrees();
        for y in 0..h { for x in 0..w {
            let kernel_texel = [x - w / 2, y - h / 2];
            let value = compute_fog_glow_kernel_value(kernel_texel, fov_per_pixel_degrees);
            sum += value as f64;
            let out_x = kernel_texel[0].rem_euclid(w);
            let out_y = kernel_texel[1].rem_euclid(h);
            spatial[(out_y * w + out_x) as usize] = value;
        } }
        let frequencies = dft_r2c_2d(&spatial, [w, h]);
        Self { needed: true, frequencies, normalization_factor: sum as f32,
               frequency_size: [w / 2 + 1, h] }
    }
    pub fn frequencies(&self) -> &[Complex32] { &self.frequencies }
    pub fn normalization_factor(&self) -> f32 { self.normalization_factor }
}

#[derive(Default)]
pub struct FogGlowKernelContainer { map: std::collections::HashMap<FogGlowKernelKey, FogGlowKernel> }
impl FogGlowKernelContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, kernel_size: i32, spatial_size: [i32; 2], field_of_view_radians: f32) -> &mut FogGlowKernel {
        let key = FogGlowKernelKey::new(kernel_size, spatial_size, field_of_view_radians);
        let entry = self.map.entry(key).or_insert_with(|| FogGlowKernel::new(kernel_size, spatial_size, field_of_view_radians));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for FogGlowKernelContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dc_equals_normalization() {
        let k = FogGlowKernel::new(16, [16, 16], 0.5);
        assert_eq!(k.frequency_size, [9, 16]);
        assert!((k.frequencies()[0].re - k.normalization_factor()).abs()
                < k.normalization_factor() * 1e-4);
    }
    #[test] fn kernel_decays_with_angle() {
        assert!(compute_fog_glow_kernel_value([0, 0], 0.1)
                > compute_fog_glow_kernel_value([10, 0], 0.1));
    }
}
