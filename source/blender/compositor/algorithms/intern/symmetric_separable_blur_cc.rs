//! Symmetric separable blur with transposed passes.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/algorithms/intern/symmetric_separable_blur.cc";
pub const ORIGINAL_LINES: u32 = 187;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultKind { Float, Float4, Color }
pub fn filter_kernel_value(kernel: FilterKernel, x: f32) -> f32 {
    let x = x.abs();
    match kernel {
        FilterKernel::Box => if x < 0.5 { 1.0 } else { 0.0 },
        FilterKernel::Tent => (1.0 - x).max(0.0),
        FilterKernel::Quadratic => if x < 0.5 { 0.75 - x * x }
            else if x < 1.5 { 0.5 * (x - 1.5) * (x - 1.5) } else { 0.0 },
        FilterKernel::Cubic => {
            if x < 1.0 { (7.0 / 6.0) * x.powi(3) - 2.0 * x * x + 8.0 / 9.0 }
            else if x < 2.0 { -(7.0 / 18.0) * x.powi(3) + 2.0 * x * x - (10.0 / 3.0) * x + 16.0 / 9.0 }
            else { 0.0 }
        }
        FilterKernel::Gaussian => (-2.0 * x * x).exp(),
        FilterKernel::Catrom => {
            if x < 1.0 { 1.5 * x.powi(3) - 2.5 * x * x + 1.0 }
            else if x < 2.0 { -0.5 * x.powi(3) + 2.5 * x * x - 4.0 * x + 2.0 } else { 0.0 }
        }
        FilterKernel::Mitch => {
            let (b, c) = (1.0 / 3.0, 1.0 / 3.0);
            if x < 1.0 { ((12.0 - 9.0*b - 6.0*c) * x.powi(3) + (-18.0 + 12.0*b + 6.0*c) * x*x
                          + (6.0 - 2.0*b)) / 6.0 }
            else if x < 2.0 { ((-b - 6.0*c) * x.powi(3) + (6.0*b + 30.0*c) * x*x
                               + (-12.0*b - 48.0*c) * x + (8.0*b + 24.0*c)) / 6.0 }
            else { 0.0 }
        }
    }
}
/// Half-kernel weights (center first), normalized for symmetric use.
pub fn symmetric_weights(kernel: FilterKernel, radius: f32) -> Vec<f32> {
    let r = radius.max(0.0);
    let n = r.ceil() as i32;
    if n == 0 { return vec![1.0]; }
    let mut w: Vec<f32> = (0..=n).map(|i| filter_kernel_value(kernel, i as f32 / r.max(1e-6))).collect();
    let sum = w[0] + 2.0 * w[1..].iter().sum::<f32>();
    if sum > 0.0 { for v in &mut w { *v /= sum; } }
    w
}
fn blur_pass_t(input: &Image, weights: &[f32]) -> Image {
    // Output is transposed relative to input, mirroring the upstream pass.
    let mut out = Image::new(input.height, input.width);
    for y in 0..input.height { for x in 0..input.width {
        let mut acc = [0.0f32; 4];
        let center = input.load_extended(x, y);
        for c in 0..4 { acc[c] += center[c] * weights[0]; }
        for (i, &w) in weights.iter().enumerate().skip(1) {
            let a = input.load_extended(x + i as i32, y);
            let b = input.load_extended(x - i as i32, y);
            for c in 0..4 { acc[c] += (a[c] + b[c]) * w; }
        }
        out.store(y, x, acc);
    } }
    out
}
pub fn get_blur_shader(kind: ResultKind) -> &'static str {
    match kind { ResultKind::Float => "compositor_symmetric_separable_blur_float",
                 _ => "compositor_symmetric_separable_blur_float4" }
}
pub fn blur_pass_gpu(size: [i32; 2], kind: ResultKind) -> GpuDispatch {
    dispatch_for(get_blur_shader(kind), size, 16)
}
pub fn blur_pass_cpu(input: &Image, radius: f32, kernel: FilterKernel) -> Image {
    blur_pass_t(input, &symmetric_weights(kernel, radius))
}
pub fn blur_pass(input: &Image, radius: f32, kernel: FilterKernel, kind: ResultKind, use_gpu: bool)
    -> (Image, Option<GpuDispatch>) {
    if use_gpu { (blur_pass_cpu(input, radius, kernel), Some(blur_pass_gpu(input.size(), kind))) }
    else { (blur_pass_cpu(input, radius, kernel), None) }
}
pub fn pad_zero(input: &Image, pad_x: i32) -> Image {
    let mut out = Image::new(input.width + 2 * pad_x.max(0), input.height);
    for y in 0..input.height { for x in 0..input.width {
        out.store(x + pad_x.max(0), y, input.load(x, y));
    } }
    out
}
pub fn symmetric_separable_blur(input: &Image, radius: [f32; 2], kernel: FilterKernel,
                                extend_bounds: bool) -> Image {
    if extend_bounds {
        let pad = [radius[0].ceil() as i32, radius[1].ceil() as i32];
        let padded = pad_zero(input, pad[0]);
        let horiz = blur_pass_cpu(&padded, radius[0], kernel);
        let padded_h = pad_zero(&horiz, pad[1]);
        blur_pass_cpu(&padded_h, radius[1], kernel)
    } else {
        let horiz = blur_pass_cpu(input, radius[0], kernel);
        blur_pass_cpu(&horiz, radius[1], kernel)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn weights_normalized() {
        let w = symmetric_weights(FilterKernel::Gaussian, 3.0);
        assert!((w[0] + 2.0 * w[1..].iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
    #[test] fn constant_image_unchanged() {
        let img = Image::from_pixels(5, 4, vec![[0.25, 0.5, 0.75, 1.0]; 20]);
        let out = symmetric_separable_blur(&img, [2.0, 2.0], FilterKernel::Tent, false);
        assert_eq!(out.size(), [5, 4]);
        assert!((out.load(2, 2)[1] - 0.5).abs() < 1e-5);
    }
}
