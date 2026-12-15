// Van Vliet recursive Gaussian blur.
//
// Self-contained Rust equivalent of the upstream compositor file.
// GPU work is represented as dispatch plans; CPU paths operate on
// plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/algorithms/intern/van_vliet_gaussian_blur.cc";
pub const ORIGINAL_LINES: u32 = 425;
pub const STATUS: &str = "written-partial: GPU dispatch as plan; coefficients computed locally instead of cached resource";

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

/// Second-order section coefficients for one Van Vliet pole pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub causal_feedforward: [f64; 2],
    pub non_causal_feedforward: [f64; 2],
    pub feedback: [f64; 2],
    pub causal_boundary: f64,
    pub non_causal_boundary: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients { pub first: Section, pub second: Section }
#[derive(Clone, Copy, Debug, Default)]
struct C64 { re: f64, im: f64 }
impl C64 {
    fn new(re: f64, im: f64) -> Self { Self { re, im } }
    fn polar(r: f64, theta: f64) -> Self { Self::new(r * theta.cos(), r * theta.sin()) }
    fn abs(self) -> f64 { self.re.hypot(self.im) }
    fn arg(self) -> f64 { self.im.atan2(self.re) }
    fn conj(self) -> Self { Self::new(self.re, -self.im) }
    fn norm(self) -> f64 { self.re * self.re + self.im * self.im }
    fn inv(self) -> Self { let n = self.norm(); Self::new(self.re / n, -self.im / n) }
    fn powi(self, n: i32) -> Self {
        let mut r = Self::new(1.0, 0.0);
        for _ in 0..n.abs() { r = r * self; }
        if n < 0 { r.inv() } else { r }
    }
}
impl std::ops::Add for C64 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.re + o.re, self.im + o.im) } }
impl std::ops::Sub for C64 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.re - o.re, self.im - o.im) } }
impl std::ops::Mul for C64 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self::new(self.re*o.re - self.im*o.im, self.re*o.im + self.im*o.re) } }
impl std::ops::Div for C64 { type Output = Self;
    fn div(self, o: Self) -> Self { self * o.inv() } }
impl std::ops::Mul<f64> for C64 { type Output = Self;
    fn mul(self, s: f64) -> Self { Self::new(self.re * s, self.im * s) } }
impl std::ops::Div<f64> for C64 { type Output = Self;
    fn div(self, s: f64) -> Self { Self::new(self.re / s, self.im / s) } }

fn scaled_poles_variance(poles: &[C64; 4], scale: f64) -> f64 {
    let mut var = C64::default();
    for &pole in poles {
        let magnitude = pole.abs().powf(1.0 / scale);
        let phase = pole.arg() / scale;
        let m1 = C64::polar(magnitude, phase);
        let m2 = (C64::new(magnitude, 0.0) - C64::polar(1.0, phase)).powi(-2);
        var = var + m1 * m2 * 2.0;
    }
    var.re
}
fn scaled_poles_variance_derivative(poles: &[C64; 4], scale: f64) -> f64 {
    let mut deriv = C64::default();
    for &pole in poles {
        let magnitude = pole.abs().powf(1.0 / scale);
        let phase = pole.arg() / scale;
        let m1 = C64::polar(magnitude, phase);
        let m2 = C64::new(magnitude, 0.0) + C64::polar(1.0, phase);
        let m3 = C64::new(pole.abs().ln(), -pole.arg());
        let d1 = (C64::new(magnitude, 0.0) - C64::polar(1.0, phase)).powi(3);
        deriv = deriv + m1 * m2 * m3 / (d1 * (scale * scale)) * 2.0;
    }
    deriv.re
}
fn find_scale_factor(poles: &[C64; 4], sigma: f64) -> f64 {
    let reference_variance = sigma * sigma;
    let mut scale = sigma / 2.0;
    for _ in 0..10 {
        let variance = scaled_poles_variance(poles, scale);
        if (reference_variance - variance).abs() < 1e-7 { return scale; }
        let derivative = scaled_poles_variance_derivative(poles, scale);
        if derivative == 0.0 { break; }
        scale -= (variance - reference_variance) / derivative;
    }
    scale
}
pub fn compute_coefficients(sigma: f32) -> Coefficients {
    let sigma = (sigma as f64).max(1e-4);
    let poles = [C64::new(1.12075, 1.27788), C64::new(1.12075, -1.27788),
                 C64::new(1.76952, 0.46611), C64::new(1.76952, -0.46611)];
    let scale = find_scale_factor(&poles, sigma);
    let mut non_causal = [C64::default(); 4];
    for (dst, &pole) in non_causal.iter_mut().zip(&poles) {
        *dst = C64::polar(pole.abs().powf(1.0 / scale), pole.arg() / scale);
    }
    let causal: [C64; 4] = non_causal.map(|p| p.inv());
    // Feedback coefficients from the non-causal poles.
    let mut gain = C64::new(1.0, 0.0);
    for &p in &non_causal { gain = gain / p; }
    let p = &non_causal;
    let b4 = gain;
    let b3 = gain * (p[0] + p[1] + p[2] + p[3]) * -1.0;
    let b2 = gain * (p[1]*p[0] + p[2]*p[0] + p[2]*p[1] + p[3]*p[0] + p[3]*p[1] + p[3]*p[2]);
    let b1 = gain * (p[2]*p[1]*p[0] + p[3]*p[1]*p[0] + p[3]*p[2]*p[0] + p[3]*p[2]*p[1]) * -1.0;
    let feedforward = 1.0 + b1.re + b2.re + b3.re + b4.re;
    let residue = |target: C64| -> C64 {
        let mut r = C64::new(1.0, 0.0);
        for &pole in &causal {
            if pole != target && pole != target.conj() { r = r * (C64::new(1.0, 0.0) - pole / target); }
        }
        C64::new(feedforward, 0.0) / r
    };
    let transfer = |target: C64| -> C64 {
        let mut r = C64::new(1.0, 0.0);
        for &pole in &causal { r = r * (C64::new(1.0, 0.0) - pole * target); }
        C64::new(feedforward, 0.0) / r
    };
    let section = |pole: C64| -> Section {
        let parallel = residue(pole) * transfer(pole);
        let pole_inv = pole.inv();
        let feedback = [-2.0 * pole.re, pole.norm()];
        let cf1 = parallel.im / pole_inv.im;
        let cf0 = parallel.re - cf1 * pole_inv.re;
        let causal_ff = [cf0, cf1];
        let non_causal_ff = [cf1 - cf0 * feedback[0], -cf0 * feedback[1]];
        let boundary = |ff: [f64; 2]| (ff[0] + ff[1]) / (1.0 + feedback[0] + feedback[1]);
        Section { causal_feedforward: causal_ff, non_causal_feedforward: non_causal_ff,
                  feedback, causal_boundary: boundary(causal_ff),
                  non_causal_boundary: boundary(non_causal_ff) }
    };
    Coefficients { first: section(causal[0]), second: section(causal[2]) }
}
impl PartialEq for C64 {
    fn eq(&self, other: &Self) -> bool { self.re == other.re && self.im == other.im }
}
pub fn compute_radius_from_sigma(sigma: f32) -> i32 { (sigma * 3.0).ceil() as i32 }
fn run_section(line: &[[f32; 4]], section: &Section, causal: bool) -> Vec<[f32; 4]> {
    let n = line.len();
    let mut out = vec![[0.0f32; 4]; n];
    if n == 0 { return out; }
    let (ff, boundary) = if causal { (section.causal_feedforward, section.causal_boundary) }
                         else { (section.non_causal_feedforward, section.non_causal_boundary) };
    let fb = section.feedback;
    let order: Vec<usize> = if causal { (0..n).collect() } else { (0..n).rev().collect() };
    // Neumann boundary condition, as upstream: previous inputs are the
    // boundary pixel and previous outputs are that pixel scaled by the
    // boundary coefficient. Index 0 is current, higher indices are older.
    let boundary_pixel = line[order[0]];
    let output_boundary = boundary_pixel.map(|c| c * boundary as f32);
    let mut inputs = [boundary_pixel; 3];
    let mut outputs = [output_boundary; 3];
    // The non-causal filter ignores the current input and starts from
    // the previous one, hence the shifted first input index.
    let first_input_index = if causal { 0 } else { 1 };
    for &i in &order {
        inputs[0] = line[i];
        let mut value = [0.0f32; 4];
        for k in 0..2 {
            for c in 0..4 {
                value[c] += (ff[k] as f32) * inputs[first_input_index + k][c]
                    - (fb[k] as f32) * outputs[k + 1][c];
            }
        }
        outputs[0] = value;
        out[i] = value;
        inputs[2] = inputs[1];
        inputs[1] = inputs[0];
        outputs[2] = outputs[1];
        outputs[1] = outputs[0];
    }
    out
}
fn blur_line(line: &[[f32; 4]], coeff: &Coefficients) -> Vec<[f32; 4]> {
    // Parallel bank, as upstream: the causal and non-causal filters of
    // both sections each run on the original input, and the output is
    // the sum of all four results (not a causal/non-causal cascade).
    let mut total = vec![[0.0f32; 4]; line.len()];
    for section in [&coeff.first, &coeff.second] {
        for causal in [true, false] {
            let result = run_section(line, section, causal);
            for (t, v) in total.iter_mut().zip(result) {
                for c in 0..4 { t[c] += v[c]; }
            }
        }
    }
    total
}
pub fn sum_causal_and_non_causal_results_cpu(a: &Image, b: &Image) -> Image {
    let mut out = Image::new(a.width, a.height);
    for y in 0..a.height { for x in 0..a.width {
        let (p, q) = (a.load(x, y), b.load(x, y));
        out.store(x, y, [p[0]+q[0], p[1]+q[1], p[2]+q[2], p[3]+q[3]]);
    } }
    out
}
pub fn sum_causal_and_non_causal_results_gpu(size: [i32; 2]) -> GpuDispatch {
    dispatch_for("compositor_van_vliet_gaussian_blur_sum", size, 16)
}
pub fn sum_causal_and_non_causal_results(a: &Image, b: &Image, use_gpu: bool)
    -> (Image, Option<GpuDispatch>) {
    (sum_causal_and_non_causal_results_cpu(a, b),
     use_gpu.then(|| sum_causal_and_non_causal_results_gpu(a.size())))
}
/// One separable pass; output transposed like the upstream implementation.
pub fn blur_pass_cpu(input: &Image, sigma: f32) -> Image {
    let coeff = compute_coefficients(sigma);
    let mut out = Image::new(input.height, input.width);
    for y in 0..input.height {
        let line: Vec<[f32; 4]> = (0..input.width).map(|x| input.load(x, y)).collect();
        let blurred = blur_line(&line, &coeff);
        for (x, v) in blurred.into_iter().enumerate() { out.store(y, x as i32, v); }
    }
    out
}
pub fn blur_pass_gpu(size: [i32; 2]) -> GpuDispatch {
    dispatch_for("compositor_van_vliet_gaussian_blur", size, 16)
}
pub fn blur_pass(input: &Image, sigma: f32, use_gpu: bool) -> (Image, Option<GpuDispatch>) {
    (blur_pass_cpu(input, sigma), use_gpu.then(|| blur_pass_gpu(input.size())))
}
pub fn van_vliet_gaussian_blur(input: &Image, sigma: [f32; 2]) -> Image {
    let horiz = blur_pass_cpu(input, sigma[0]);
    blur_pass_cpu(&horiz, sigma[1])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constant_preserved_approximately() {
        let img = Image::from_pixels(16, 16, vec![[0.5, 0.5, 0.5, 1.0]; 256]);
        let out = van_vliet_gaussian_blur(&img, [2.0, 2.0]);
        assert!((out.load(8, 8)[0] - 0.5).abs() < 0.05);
    }
    #[test] fn radius_grows_with_sigma() {
        assert!(compute_radius_from_sigma(4.0) > compute_radius_from_sigma(1.0));
    }
}
