//! Rust port of upstream Blender file `intern/cycles/kernel/device/cuda/compat.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cuda/compat.h";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written-partial: CUDA texture objects modelled as bilinear texel fetch";

pub const KERNEL_GPU: bool = true;
pub const KERNEL_CUDA: bool = true;
pub const WARP_SIZE_NOTE: &str = "warpSize is 32 on CUDA; ballot mask is 32-bit";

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

pub const WARP_SIZE: u32 = 32;
pub fn ballot32(predicates: &[bool]) -> u32 { ballot(predicates) as u32 }
pub fn thread_mask32(lane: u32) -> u32 {
    if lane >= 32 { u32::MAX } else { u32::MAX >> (32 - lane) }
}
/// CUtexObject handle; reads are bilinear over the bound texels.
#[derive(Clone, Debug)]
pub struct TextureObject { pub texels: Vec<[f32; 4]>, pub width: usize, pub height: usize }
impl TextureObject {
    pub fn read_2d(&self, u: f32, v: f32) -> [f32; 4] {
        let x = (u * self.width as f32 - 0.5).clamp(0.0, (self.width - 1) as f32);
        let y = (v * self.height as f32 - 0.5).clamp(0.0, (self.height - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |xx: usize, yy: usize| self.texels[yy * self.width + xx];
        let mut out = [0.0f32; 4];
        for c in 0..4 {
            out[c] = (at(x0, y0)[c] * (1.0 - fx) + at(x1, y0)[c] * fx) * (1.0 - fy)
                   + (at(x0, y1)[c] * (1.0 - fx) + at(x1, y1)[c] * fx) * fy;
        }
        out
    }
    pub fn read_2d_scalar(&self, u: f32, v: f32) -> f32 { self.read_2d(u, v)[0] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn warp_ops() {
        assert_eq!(warp_reduce_add(&[1, 2, 3, 4]), 10);
        assert_eq!(warp_reduce_min(&[5, 2, 9]), 2);
        assert_eq!(warp_exclusive_scan_add(&[1, 2, 3]), vec![0, 1, 3]);
        assert_eq!(ballot32(&[true, false, true]), 0b101);
        assert_eq!(thread_mask32(3), 0b111);
        assert!((half_to_float(float_to_half(1.5)) - 1.5).abs() < 1e-6);
        assert_eq!(float_as_uint(uint_as_float(0x3f80_0000)), 0x3f80_0000);
    }
}
