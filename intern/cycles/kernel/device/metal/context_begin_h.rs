//! Rust port of upstream Blender file `intern/cycles/kernel/device/metal/context_begin.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/metal/context_begin.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: Metal texture sampling modelled over texel data";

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

/// MetalKernelContext: resource bindings plus texture fetch adapters.
/// Image handles pack texture id in the low half, sampler id high.
#[derive(Clone, Debug, Default)]
pub struct Texture2d { pub texels: Vec<Float4>, pub width: usize, pub height: usize }
#[derive(Clone, Copy, Debug, Default)]
pub struct Sampler { pub linear: bool }
#[derive(Clone, Debug, Default)]
pub struct MetalAncillaries { pub textures: Vec<Texture2d>, pub samplers: Vec<Sampler> }
#[derive(Clone, Debug, Default)]
pub struct MetalKernelContext {
    pub ancillaries: Option<MetalAncillaries>, pub has_launch_params: bool,
}
impl MetalKernelContext {
    pub fn new(ancillaries: Option<MetalAncillaries>) -> Self {
        Self { ancillaries, has_launch_params: true }
    }
    pub fn unpack(handle: u64) -> (usize, usize) {
        (handle as u32 as usize, (handle >> 32) as usize)
    }
    pub fn image_object_read_2d(&self, handle: u64, x: f32, y: f32) -> Float4 {
        let (tid, sid) = Self::unpack(handle);
        let anc = match &self.ancillaries { Some(a) => a, None => return Float4::default() };
        let tex = match anc.textures.get(tid) { Some(t) => t, None => return Float4::default() };
        let _sampler = anc.samplers.get(sid);
        let px = ((x * tex.width as f32 - 0.5).round() as i32)
            .clamp(0, tex.width as i32 - 1) as usize;
        let py = ((y * tex.height as f32 - 0.5).round() as i32)
            .clamp(0, tex.height as i32 - 1) as usize;
        tex.texels[py * tex.width + px]
    }
    pub fn image_object_read_2d_scalar(&self, handle: u64, x: f32, y: f32) -> f32 {
        self.image_object_read_2d(handle, x, y).x
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn texture_fetch() {
        let anc = MetalAncillaries {
            textures: vec![Texture2d { texels: vec![Float4::new(1.0, 0.0, 0.0, 1.0)],
                                       width: 1, height: 1 }],
            samplers: vec![Sampler::default()],
        };
        let ctx = MetalKernelContext::new(Some(anc));
        assert_eq!(ctx.image_object_read_2d(0, 0.5, 0.5).x, 1.0);
        assert_eq!(MetalKernelContext::unpack(3 | (5u64 << 32)), (3, 5));
    }
}
