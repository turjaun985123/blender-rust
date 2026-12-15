//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/image.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/image.h";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: UDIM/tile descriptor mapping lives in kernel/util/image headers; sampling math and dispatch ported";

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

pub const KERNEL_IMAGE_NONE: i32 = -1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Linear, Cubic, Smart, Closest }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageDataType { Float, Byte, Half, Float4, Byte4, Half4, Ushort4 }
impl ImageDataType { pub fn is_color(self) -> bool {
    matches!(self, Self::Float4 | Self::Byte4 | Self::Half4 | Self::Ushort4) } }
#[derive(Clone, Copy, Debug)]
pub struct KernelImageInfo {
    pub width: i32, pub height: i32, pub inv_width: f32, pub inv_height: f32,
    pub data_type: ImageDataType, pub interpolation: Interpolation,
}
impl KernelImageInfo {
    pub fn new(width: i32, height: i32, data_type: ImageDataType, interpolation: Interpolation) -> Self {
        Self { width, height, inv_width: 1.0 / width as f32, inv_height: 1.0 / height as f32,
               data_type, interpolation }
    }
}
pub fn frac(x: f32) -> (f32, i32) {
    let i = x as i32 - if x < 0.0 { 1 } else { 0 };
    (x - i as f32, i)
}
pub fn cubic_w0(a: f32) -> f32 { (a * (a * (-a + 3.0) - 3.0) + 1.0) / 6.0 }
pub fn cubic_w1(a: f32) -> f32 { (a * a * (3.0 * a - 6.0) + 4.0) / 6.0 }
pub fn cubic_w2(a: f32) -> f32 { (a * (a * (-3.0 * a + 3.0) + 3.0) + 1.0) / 6.0 }
pub fn cubic_w3(a: f32) -> f32 { a * a * a / 6.0 }
pub fn cubic_g0(a: f32) -> f32 { cubic_w0(a) + cubic_w1(a) }
pub fn cubic_g1(a: f32) -> f32 { cubic_w2(a) + cubic_w3(a) }
pub fn cubic_h0(a: f32) -> f32 { cubic_w1(a) / cubic_g0(a) - 1.0 }
pub fn cubic_h1(a: f32) -> f32 { cubic_w3(a) / cubic_g1(a) + 1.0 }
/// Bilinear fetch with clamp-to-edge, standing in for texture hardware.
pub fn bilinear(texels: &[Float4], info: &KernelImageInfo, u: f32, v: f32) -> Float4 {
    let x = (u * info.width as f32 - 0.5).clamp(0.0, (info.width - 1) as f32);
    let y = (v * info.height as f32 - 0.5).clamp(0.0, (info.height - 1) as f32);
    let (fx, ix) = frac(x); let (fy, iy) = frac(y);
    let at = |xx: i32, yy: i32| texels[(yy.min(info.height - 1).max(0) * info.width
        + xx.min(info.width - 1).max(0)) as usize];
    let lerp4 = |a: Float4, b: Float4, t: f32| Float4::new(
        mix(a.x, b.x, t), mix(a.y, b.y, t), mix(a.z, b.z, t), mix(a.w, b.w, t));
    lerp4(lerp4(at(ix, iy), at(ix + 1, iy), fx),
          lerp4(at(ix, iy + 1), at(ix + 1, iy + 1), fx), fy)
}
/// Fast bicubic via 4 bilinear lookups (CUDA samples technique).
pub fn kernel_image_interp_bicubic(texels: &[Float4], info: &KernelImageInfo, uv: Float2) -> Float4 {
    let x = uv.x * info.width as f32 - 0.5;
    let y = uv.y * info.height as f32 - 0.5;
    let px = x.floor(); let py = y.floor();
    let fx = x - px; let fy = y - py;
    let (g0x, g1x) = (cubic_g0(fx), cubic_g1(fx));
    let x0 = (px + cubic_h0(fx) + 0.5) * info.inv_width;
    let x1 = (px + cubic_h1(fx) + 0.5) * info.inv_width;
    let y0 = (py + cubic_h0(fy) + 0.5) * info.inv_height;
    let y1 = (py + cubic_h1(fy) + 0.5) * info.inv_height;
    let s = |u: f32, v: f32| bilinear(texels, info, u, v);
    let a = s(x0, y0); let b = s(x1, y0); let c = s(x0, y1); let d = s(x1, y1);
    let (g0y, g1y) = (cubic_g0(fy), cubic_g1(fy));
    Float4::new(
        g0y * (g0x * a.x + g1x * b.x) + g1y * (g0x * c.x + g1x * d.x),
        g0y * (g0x * a.y + g1x * b.y) + g1y * (g0x * c.y + g1x * d.y),
        g0y * (g0x * a.z + g1x * b.z) + g1y * (g0x * c.z + g1x * d.z),
        g0y * (g0x * a.w + g1x * b.w) + g1y * (g0x * c.w + g1x * d.w))
}
pub fn kernel_image_interp(texels: &[Float4], info: Option<&KernelImageInfo>,
                           image_texture_id: i32, uv: Float2, missing: Float4) -> Float4 {
    if image_texture_id == KERNEL_IMAGE_NONE { return missing; }
    let info = match info { Some(i) => i, None => return missing };
    let cubic = matches!(info.interpolation, Interpolation::Cubic | Interpolation::Smart);
    if info.data_type.is_color() {
        if cubic { kernel_image_interp_bicubic(texels, info, uv) }
        else { bilinear(texels, info, uv.x, uv.y) }
    } else {
        let f = if cubic { kernel_image_interp_bicubic(texels, info, uv).x }
                else { bilinear(texels, info, uv.x, uv.y).x };
        Float4::new(f, f, f, 1.0)
    }
}
/// UDIM tile coordinate from uv (1001-based), -1 outside the grid.
pub fn udim_tile(uv: Float2) -> i32 {
    let (u, v) = (uv.x.floor() as i32, uv.y.floor() as i32);
    if (0..10).contains(&u) && v >= 0 { 1001 + u + 10 * v } else { KERNEL_IMAGE_NONE }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cubic_weights_sum_to_one() {
        for a in [0.0f32, 0.25, 0.5, 0.9] {
            assert!((cubic_w0(a) + cubic_w1(a) + cubic_w2(a) + cubic_w3(a) - 1.0).abs() < 1e-6);
        }
    }
    #[test] fn constant_image_samples_constant() {
        let info = KernelImageInfo::new(4, 4, ImageDataType::Float4, Interpolation::Cubic);
        let tex = vec![Float4::new(0.2, 0.4, 0.6, 1.0); 16];
        let s = kernel_image_interp(&tex, Some(&info), 0, Float2 { x: 0.5, y: 0.5 },
                                    Float4::default());
        assert!((s.x - 0.2).abs() < 1e-5 && (s.z - 0.6).abs() < 1e-5);
        assert_eq!(kernel_image_interp(&tex, None, KERNEL_IMAGE_NONE,
                                       Float2::default(), Float4::new(1.0,0.0,1.0,1.0)).x, 1.0);
        assert_eq!(udim_tile(Float2 { x: 2.5, y: 1.5 }), 1013);
    }
}
