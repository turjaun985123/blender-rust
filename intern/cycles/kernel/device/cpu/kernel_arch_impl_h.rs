//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/kernel_arch_impl.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/kernel_arch_impl.h";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written-partial: integrator/shader bodies live in integrator and svm headers; dispatch, film-convert math and queue loop ported";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l = self.len(); if l > 0.0 { self * (1.0 / l) } else { self } }
    pub fn min_comp(self) -> f32 { self.x.min(self.y).min(self.z) }
    pub fn max_comp(self) -> f32 { self.x.max(self.y).max(self.z) }
}
impl std::ops::Add for Float3 { type Output = Self; fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Float3 { type Output = Self; fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<f32> for Float3 { type Output = Self; fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Div<f32> for Float3 { type Output = Self; fn div(self, s: f32) -> Self { self * (1.0 / s) } }
impl std::ops::Neg for Float3 { type Output = Self; fn neg(self) -> Self { self * -1.0 } }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
}
pub fn saturate(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.clamp(lo, hi) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Implementation side of the per-arch kernels: megakernel loop over
/// work tiles, shader-eval dispatch and film conversion math.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadeKernel { Megakernel }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitKernel { FromCamera, FromBake }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderEval { Background, Displace, CurveShadowTransparency, VolumeDensity }
impl ShaderEval {
    pub fn name(self) -> &'static str {
        match self { Self::Background => "shader_eval_background",
                     Self::Displace => "shader_eval_displace",
                     Self::CurveShadowTransparency => "shader_eval_curve_shadow_transparency",
                     Self::VolumeDensity => "shader_eval_volume_density" }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkTile { pub x: i32, pub y: i32, pub w: i32, pub h: i32,
                      pub start_sample: i32, pub num_samples: i32 }
/// Megakernel: every pixel/sample of the tile is visited once; the
/// callback stands in for the integrator body. Returns paths traced.
pub fn integrator_megakernel<F: FnMut(i32, i32, i32)>(tile: &WorkTile, mut shade: F) -> u64 {
    let mut paths = 0u64;
    for sample in 0..tile.num_samples {
        for y in 0..tile.h { for x in 0..tile.w {
            shade(tile.x + x, tile.y + y, tile.start_sample + sample); paths += 1;
        } }
    }
    paths
}
/// Init kernels report whether any path was queued.
pub fn integrator_init<F: FnMut(i32, i32, i32) -> bool>(tile: &WorkTile, mut init: F) -> bool {
    let mut any = false;
    for sample in 0..tile.num_samples {
        for y in 0..tile.h { for x in 0..tile.w {
            any |= init(tile.x + x, tile.y + y, tile.start_sample + sample);
        } }
    }
    any
}
// Film conversion variants (float and half-rgba share the math).
pub fn film_convert_depth(depth: f32) -> f32 { depth }
pub fn film_convert_mist(depth: f32, start: f32, inv_depth: f32, falloff: f32) -> f32 {
    if depth <= start { 0.0 } else { saturate(((depth - start) * inv_depth).powf(falloff)) }
}
pub fn film_convert_sample_count(count: f32) -> f32 { count }
pub fn film_convert_rgbe(c: Float3) -> [u8; 4] {
    let v = c.max_comp();
    if v < 1e-32 { return [0, 0, 0, 0]; }
    let (m, e) = frexp(v);
    let scale = m * 256.0 / v;
    [(c.x * scale) as u8, (c.y * scale) as u8, (c.z * scale) as u8, (e + 128) as u8]
}
fn frexp(v: f32) -> (f32, i32) {
    let bits = v.to_bits(); let e = ((bits >> 23) & 0xff) as i32 - 126;
    (f32::from_bits((bits & 0x807f_ffff) | (126 << 23)), e)
}
pub fn film_convert_combined(c: Float4, exposure: f32) -> Float4 {
    Float4::new(c.x * exposure, c.y * exposure, c.z * exposure, c.w)
}
pub fn film_convert_motion(m: Float4) -> Float4 { m }
pub fn film_convert_cryptomatte(id: f32, coverage: f32) -> Float4 {
    Float4::new(id, coverage, 0.0, 0.0)
}
pub fn film_convert_shadow_catcher(c: Float4, alpha: f32) -> Float4 {
    Float4::new(c.x, c.y, c.z, alpha)
}
pub fn film_convert_light_path(c: Float4) -> Float4 { c }
pub fn film_convert_float(v: f32) -> f32 { v }
pub fn film_convert_float3(c: Float3) -> Float3 { c }
pub fn film_convert_float4(c: Float4) -> Float4 { c }
pub fn film_convert_volume_majorant(v: f32) -> f32 { v }
/// Adaptive sampling: variance-based convergence test and 3-tap filter.
pub fn adaptive_sampling_convergence_check(variance: f32, threshold: f32, samples: i32,
                                           min_samples: i32) -> bool {
    samples >= min_samples && variance <= threshold * threshold
}
pub fn adaptive_sampling_filter_x(row: &[f32]) -> Vec<f32> { filter_3tap(row) }
pub fn adaptive_sampling_filter_y(col: &[f32]) -> Vec<f32> { filter_3tap(col) }
fn filter_3tap(v: &[f32]) -> Vec<f32> {
    v.iter().enumerate().map(|(i, &x)| {
        let l = if i == 0 { x } else { v[i - 1] };
        let r = if i + 1 == v.len() { x } else { v[i + 1] };
        0.25 * l + 0.5 * x + 0.25 * r
    }).collect()
}
pub fn cryptomatte_postprocess(ids: &mut [(f32, f32)]) {
    ids.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn megakernel_visits_all() {
        let tile = WorkTile { x: 0, y: 0, w: 4, h: 3, start_sample: 2, num_samples: 5 };
        assert_eq!(integrator_megakernel(&tile, |_, _, _| {}), 60);
        assert!(integrator_init(&tile, |x, _, _| x == 3));
    }
    #[test] fn film_math() {
        assert_eq!(film_convert_mist(5.0, 10.0, 0.1, 1.0), 0.0);
        assert!((film_convert_mist(15.0, 10.0, 0.1, 1.0) - 0.5).abs() < 1e-6);
        assert_eq!(film_convert_rgbe(Float3::default()), [0, 0, 0, 0]);
        assert!(adaptive_sampling_convergence_check(0.001, 0.1, 16, 4));
    }
}
