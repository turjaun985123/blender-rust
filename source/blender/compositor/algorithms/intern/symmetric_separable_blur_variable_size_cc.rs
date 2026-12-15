//! Variable-radius symmetric separable blur.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/algorithms/intern/symmetric_separable_blur_variable_size.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: GPU dispatch as plan; weights computed locally instead of cached resource";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKernel { Box, Tent, Quadratic, Cubic, Gaussian, Catrom, Mitch }
pub fn kernel_value(kernel: FilterKernel, x: f32) -> f32 {
    let x = x.abs();
    match kernel {
        FilterKernel::Box => if x < 0.5 { 1.0 } else { 0.0 },
        FilterKernel::Tent => (1.0 - x).max(0.0),
        FilterKernel::Gaussian => (-2.0 * x * x).exp(),
        FilterKernel::Quadratic => if x < 0.5 { 0.75 - x*x }
            else if x < 1.5 { 0.5 * (x - 1.5).powi(2) } else { 0.0 },
        FilterKernel::Cubic | FilterKernel::Catrom | FilterKernel::Mitch => {
            if x < 1.0 { 1.5 * x.powi(3) - 2.5 * x * x + 1.0 }
            else if x < 2.0 { -0.5 * x.powi(3) + 2.5 * x * x - 4.0 * x + 2.0 } else { 0.0 }
        }
    }
}
/// Weight table sampled bilinearly by normalized offset, as upstream does.
pub fn weights_table(kernel: FilterKernel, resolution: i32) -> Vec<f32> {
    let n = resolution.max(1);
    (0..=n).map(|i| kernel_value(kernel, i as f32 / n as f32)).collect()
}
fn sample_weights(table: &[f32], u: f32) -> f32 {
    if table.is_empty() { return 0.0; }
    let pos = (u.clamp(0.0, 1.0) * (table.len() - 1) as f32).clamp(0.0, (table.len() - 1) as f32);
    let i = pos.floor() as usize;
    let f = pos - i as f32;
    let a = table[i];
    let b = table[(i + 1).min(table.len() - 1)];
    a + (b - a) * f
}
fn blur_pass(input: &Image, radius: &Image, table: &[f32], is_vertical: bool) -> Image {
    let mut out = Image::new(input.height, input.width);
    for y in 0..input.height { for x in 0..input.width {
        let r_texel = if is_vertical { radius.load_extended(y, x) } else { radius.load_extended(x, y) };
        let r = r_texel[0].max(0.0) as i32;
        let center_weight = table.first().copied().unwrap_or(1.0);
        let mut acc = [0.0f32; 4];
        let mut acc_w = center_weight;
        let center = input.load(x, y);
        for c in 0..4 { acc[c] += center[c] * center_weight; }
        for i in 1..=r {
            let w = sample_weights(table, (i as f32 + 0.5) / (r + 1) as f32);
            let a = input.load_extended(x + i, y);
            let b = input.load_extended(x - i, y);
            for c in 0..4 { acc[c] += (a[c] + b[c]) * w; }
            acc_w += 2.0 * w;
        }
        if acc_w > 0.0 { for c in 0..4 { acc[c] /= acc_w; } }
        out.store(y, x, acc);
    } }
    out
}
pub fn horizontal_pass_cpu(input: &Image, radius: &Image, resolution: i32,
                           kernel: FilterKernel) -> Image {
    blur_pass(input, radius, &weights_table(kernel, resolution), false)
}
pub fn horizontal_pass_gpu(size: [i32; 2]) -> GpuDispatch {
    dispatch_for("compositor_symmetric_separable_blur_variable_size", size, 16)
}
pub fn horizontal_pass(input: &Image, radius: &Image, resolution: i32, kernel: FilterKernel,
                       use_gpu: bool) -> (Image, Option<GpuDispatch>) {
    let out = horizontal_pass_cpu(input, radius, resolution, kernel);
    (out, use_gpu.then(|| horizontal_pass_gpu(input.size())))
}
pub fn vertical_pass_cpu(input: &Image, radius: &Image, resolution: i32,
                         kernel: FilterKernel) -> Image {
    blur_pass(input, radius, &weights_table(kernel, resolution), true)
}
pub fn vertical_pass_gpu(size: [i32; 2]) -> GpuDispatch {
    dispatch_for("compositor_symmetric_separable_blur_variable_size", size, 16)
}
pub fn vertical_pass(input: &Image, radius: &Image, resolution: i32, kernel: FilterKernel,
                     use_gpu: bool) -> (Image, Option<GpuDispatch>) {
    let out = vertical_pass_cpu(input, radius, resolution, kernel);
    (out, use_gpu.then(|| vertical_pass_gpu(input.size())))
}
pub fn symmetric_separable_blur_variable_size(input: &Image, radius: &Image,
                                              kernel: FilterKernel) -> Image {
    let max_radius = radius.pixels.iter().map(|p| p[0]).fold(0.0f32, f32::max);
    let resolution = (max_radius.ceil() as i32).max(1);
    let horiz = horizontal_pass_cpu(input, radius, resolution, kernel);
    vertical_pass_cpu(&horiz, radius, resolution, kernel)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn zero_radius_is_identity() {
        let img = Image::from_pixels(3, 2, (0..6).map(|i| [i as f32, 0.0, 0.0, 1.0]).collect());
        let radius = Image::new(3, 2);
        let out = symmetric_separable_blur_variable_size(&img, &radius, FilterKernel::Gaussian);
        assert_eq!(out.pixels, img.pixels);
    }
    #[test] fn blur_spreads_impulse() {
        let mut px = vec![[0.0; 4]; 25]; px[12] = [1.0, 1.0, 1.0, 1.0];
        let img = Image::from_pixels(5, 5, px);
        let radius = Image::from_pixels(5, 5, vec![[2.0, 0.0, 0.0, 0.0]; 25]);
        let out = symmetric_separable_blur_variable_size(&img, &radius, FilterKernel::Tent);
        assert!(out.load(2, 2)[0] < 1.0 && out.load(1, 2)[0] > 0.0);
    }
}
