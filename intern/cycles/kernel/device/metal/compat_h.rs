//! Rust port of upstream Blender file `intern/cycles/kernel/device/metal/compat.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/metal/compat.h";
pub const ORIGINAL_LINES: u32 = 464;
pub const STATUS: &str = "written-partial: Metal texture/sampler/RT objects modelled as data; simdgroup collectives ported";

pub const KERNEL_GPU: bool = true;
pub const KERNEL_METAL: bool = true;
pub const WARP_SIZE_NOTE: &str = "simdgroup width is device dependent (32 on Apple GPUs)";

/// One warp/wavefront of lanes, modelled explicitly so the collective
/// operations below have exactly the original lane semantics.
#[derive(Clone, Debug, PartialEq)]
pub struct Warp<T> { pub lanes: Vec<T> }
impl<T: Copy> Warp<T> {
    pub fn new(lanes: Vec<T>) -> Self { Self { lanes } }
    pub fn size(&self) -> u32 { self.lanes.len() as u32 }
    pub fn leader(&self, lane: u32) -> bool { lane % self.size().max(1) == 0 }
    pub fn broadcast(&self, lane: u32) -> Option<T> { self.lanes.get(lane as usize).copied() }
    pub fn shuffle_down(&self, lane: u32, offset: u32) -> Option<T> {
        self.lanes.get((lane + offset) as usize).copied()
    }
}
pub fn warp_reduce_add(lanes: &[i32]) -> i32 {
    // Butterfly reduction, as in the shuffle loop of the original.
    let mut v = lanes.to_vec(); let mut off = (v.len() / 2).max(1);
    while off > 0 && v.len() > 1 {
        for i in 0..v.len() { if i + off < v.len() { v[i] += v[i + off]; } }
        if off == 1 { break; } off /= 2;
    }
    v.first().copied().unwrap_or(0)
}
pub fn warp_reduce_min(lanes: &[u32]) -> u32 {
    let mut v = lanes.to_vec(); let mut off = (v.len() / 2).max(1);
    while off > 0 && v.len() > 1 {
        for i in 0..v.len() { if i + off < v.len() { v[i] = v[i].min(v[i + off]); } }
        if off == 1 { break; } off /= 2;
    }
    v.first().copied().unwrap_or(u32::MAX)
}
pub fn warp_exclusive_scan_add(lanes: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(lanes.len()); let mut acc = 0;
    for &x in lanes { out.push(acc); acc += x; } out
}
pub fn ballot(predicates: &[bool]) -> u64 {
    predicates.iter().enumerate().fold(0u64, |m, (i, &p)| if p && i < 64 { m | (1u64 << i) } else { m })
}
pub fn ballot_count(predicates: &[bool]) -> u32 { ballot(predicates).count_ones() }
pub fn ballot_exclusive_rank(predicates: &[bool], lane: u32) -> u32 {
    predicates.iter().take(lane as usize).filter(|&&p| p).count() as u32
}
pub fn thread_mask(lane: u32) -> u64 { if lane >= 64 { u64::MAX } else { (1u64 << lane) - 1 } }
pub fn global_id_x(block_idx: u32, block_dim: u32, thread_idx: u32) -> u32 {
    block_idx * block_dim + thread_idx
}
pub fn global_size_x(grid_dim: u32, block_dim: u32) -> u32 { grid_dim * block_dim }
pub fn warp_index(thread_idx: u32, warp_size: u32) -> u32 { thread_idx / warp_size.max(1) }
pub fn thread_warp(thread_idx: u32, warp_size: u32) -> u32 { thread_idx % warp_size.max(1) }
pub fn num_warps(block_dim: u32, warp_size: u32) -> u32 { block_dim / warp_size.max(1) }
/// IEEE-754 binary16 conversion (round-to-nearest-even), the semantics of
/// the device half intrinsics used through this header.
pub fn float_to_half(f: f32) -> u16 {
    let b = f.to_bits(); let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xff) as i32; let frac = b & 0x7f_ffff;
    if exp == 0xff { return sign | 0x7c00 | if frac != 0 { 0x200 } else { 0 }; }
    let e = exp - 112;
    if e >= 31 { return sign | 0x7c00; }
    if e <= 0 {
        if e < -10 { return sign; }
        let m = frac | 0x80_0000; let shift = (14 - e) as u32;
        let mut h = (m >> shift) as u16;
        if (m >> (shift - 1)) & 1 == 1 && ((m & ((1u32 << (shift - 1)) - 1)) != 0 || h & 1 == 1) { h += 1; }
        return sign | h;
    }
    let mut h = sign | ((e as u16) << 10) | (frac >> 13) as u16;
    if frac & 0x1000 != 0 && (frac & 0xfff != 0 || h & 1 == 1) { h += 1; }
    h
}
pub fn half_to_float(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0f32 } else { 1.0 };
    let exp = ((h >> 10) & 0x1f) as i32; let frac = (h & 0x3ff) as f32;
    match exp {
        0 => sign * (frac / 1024.0) * 2f32.powi(-14),
        31 => if frac == 0.0 { sign * f32::INFINITY } else { f32::NAN },
        _ => sign * (1.0 + frac / 1024.0) * 2f32.powi(exp - 15),
    }
}
pub fn uint_as_float(x: u32) -> f32 { f32::from_bits(x) }
pub fn float_as_uint(x: f32) -> u32 { x.to_bits() }
pub fn int_as_float(x: i32) -> f32 { f32::from_bits(x as u32) }
pub fn float_as_int(x: f32) -> i32 { x.to_bits() as i32 }
/// Fast-math aliases the header maps onto device intrinsics.
pub fn fast_cos(x: f32) -> f32 { x.cos() }
pub fn fast_sin(x: f32) -> f32 { x.sin() }
pub fn fast_pow(x: f32, y: f32) -> f32 { x.powf(y) }
pub fn fast_tan(x: f32) -> f32 { x.tan() }
pub fn fast_log(x: f32) -> f32 { x.ln() }
pub fn fast_exp(x: f32) -> f32 { x.exp() }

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

pub const MAX_KERNEL_PARAMS: usize = 24; // FN0..FN24 parameter structs
/// Parameter-struct arity selected by PARAMS_MAKER.
pub fn params_maker_arity(num_params: usize) -> Option<usize> {
    if num_params <= MAX_KERNEL_PARAMS { Some(num_params) } else { None }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Int2 { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Int3 { pub x: i32, pub y: i32, pub z: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Int4 { pub x: i32, pub y: i32, pub z: i32, pub w: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uint2 { pub x: u32, pub y: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uint3 { pub x: u32, pub y: u32, pub z: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uint4 { pub x: u32, pub y: u32, pub z: u32, pub w: u32 }
pub fn make_float2(x: f32, y: f32) -> Float2 { Float2 { x, y } }
pub fn make_float3(x: f32, y: f32, z: f32) -> Float3 { Float3::new(x, y, z) }
pub fn make_float4(x: f32, y: f32, z: f32, w: f32) -> Float4 { Float4::new(x, y, z, w) }
pub fn make_int2(x: i32, y: i32) -> Int2 { Int2 { x, y } }
pub fn make_int3(x: i32, y: i32, z: i32) -> Int3 { Int3 { x, y, z } }
pub fn make_int4(x: i32, y: i32, z: i32, w: i32) -> Int4 { Int4 { x, y, z, w } }
pub fn make_uint2(x: u32, y: u32) -> Uint2 { Uint2 { x, y } }
pub fn make_uint3(x: u32, y: u32, z: u32) -> Uint3 { Uint3 { x, y, z } }
pub fn make_uint4(x: u32, y: u32, z: u32, w: u32) -> Uint4 { Uint4 { x, y, z, w } }
/// metal:: math aliases used through the header.
pub fn metal_clamp(x: f32, lo: f32, hi: f32) -> f32 { x.clamp(lo, hi) }
pub fn metal_saturate(x: f32) -> f32 { saturate(x) }
pub fn metal_faceforward(n: Float3, i: Float3, nref: Float3) -> Float3 {
    if nref.dot(i) < 0.0 { n } else { -n }
}
pub fn metal_reflect(i: Float3, n: Float3) -> Float3 { i - n * (2.0 * n.dot(i)) }
pub fn metal_refract(i: Float3, n: Float3, eta: f32) -> Float3 {
    let cos_i = -n.dot(i);
    let k = 1.0 - eta * eta * (1.0 - cos_i * cos_i);
    if k < 0.0 { Float3::default() } else { i * eta + n * (eta * cos_i - k.sqrt()) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressMode { ClampToEdge, Repeat, MirroredRepeat, ClampToZero }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetalSamplerEntry { pub address: AddressMode, pub linear: bool }
#[derive(Clone, Debug)]
pub struct Texture2dParamsMetal { pub texels: Vec<Float4>, pub width: usize, pub height: usize }
impl Texture2dParamsMetal {
    pub fn sample(&self, sampler: &MetalSamplerEntry, uv: Float2) -> Float4 {
        let wrap = |t: f32| match sampler.address {
            AddressMode::Repeat => t - t.floor(),
            AddressMode::MirroredRepeat => { let m = t.rem_euclid(2.0); if m > 1.0 { 2.0 - m } else { m } }
            _ => t.clamp(0.0, 1.0),
        };
        let (u, v) = (wrap(uv.x), wrap(uv.y));
        if sampler.address == AddressMode::ClampToZero
            && !(0.0..=1.0).contains(&uv.x) { return Float4::default(); }
        let x = ((u * self.width as f32 - 0.5).round() as i32)
            .clamp(0, self.width as i32 - 1) as usize;
        let y = ((v * self.height as f32 - 0.5).round() as i32)
            .clamp(0, self.height as i32 - 1) as usize;
        self.texels[y * self.width + x]
    }
}
#[derive(Clone, Debug, Default)]
pub struct MetalAncillaries {
    pub textures: Vec<Texture2dParamsMetal>, pub samplers: Vec<MetalSamplerEntry>,
}
/// Packed texture handle: low 32 bits texture id, high 32 sampler id.
pub fn pack_image_object(texture_id: u32, sampler_id: u32) -> u64 {
    texture_id as u64 | ((sampler_id as u64) << 32)
}
pub fn unpack_image_object(handle: u64) -> (u32, u32) {
    (handle as u32, (handle >> 32) as u32)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MetalRtBlasWrapper { pub blas_id: u64, pub instance_count: u32 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn metal_compat() {
        assert_eq!(params_maker_arity(24), Some(24));
        assert_eq!(params_maker_arity(25), None);
        assert_eq!(unpack_image_object(pack_image_object(3, 5)), (3, 5));
        let r = metal_reflect(Float3::new(1.0, -1.0, 0.0).normalize(), Float3::new(0.0, 1.0, 0.0));
        assert!(r.y > 0.0);
        assert_eq!(warp_reduce_add(&[1, 2, 3, 4]), 10);
    }
}
