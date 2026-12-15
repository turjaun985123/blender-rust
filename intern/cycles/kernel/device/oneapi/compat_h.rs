//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/compat.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/compat.h";
pub const ORIGINAL_LINES: u32 = 315;
pub const STATUS: &str = "written-partial: SYCL subgroup collectives modelled over lane arrays";

pub const KERNEL_GPU: bool = true;
pub const KERNEL_ONEAPI: bool = true;
pub const WARP_SIZE_NOTE: &str = "sub-group width is kernel dependent (8/16/32)";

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

pub const KERNEL_64_BIT: bool = true;
pub const SUBGROUP_WIDTHS: &[u32] = &[8, 16, 32];
pub fn valid_subgroup_width(w: u32) -> bool { SUBGROUP_WIDTHS.contains(&w) }
/// Kernel name wrapper: SYCL kernels are named types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelName(pub &'static str);
impl KernelName {
    pub fn sycl_name(self) -> String { format!("ccl_gpu_kernel_{}", self.0) }
    pub fn from_sycl_name(name: &str) -> Option<&str> { name.strip_prefix("ccl_gpu_kernel_") }
}
/// Lambda pass object carrying captured state into queue kernels.
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelLambda { pub kernel_index: i32 }
impl KernelLambda {
    pub fn call(&self, queued_kernel: i32) -> bool { queued_kernel == self.kernel_index }
}
/// Specialization constants read through the kernel handler.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpecConstants { pub embree_features: u32, pub kernel_features: u64 }
pub fn subgroup_broadcast<T: Copy>(lanes: &[T], lane: u32) -> Option<T> {
    lanes.get(lane as usize).copied()
}
pub fn subgroup_shuffle_down<T: Copy>(lanes: &[T], lane: u32, offset: u32) -> Option<T> {
    lanes.get((lane + offset) as usize).copied()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn oneapi_compat() {
        assert!(valid_subgroup_width(16) && !valid_subgroup_width(64));
        assert_eq!(KernelName("integrator_reset").sycl_name(), "ccl_gpu_kernel_integrator_reset");
        assert_eq!(KernelName::from_sycl_name("ccl_gpu_kernel_reset"), Some("reset"));
        assert_eq!(warp_exclusive_scan_add(&[2, 2, 2]), vec![0, 2, 4]);
        assert_eq!(int_as_float(float_as_int(2.5)), 2.5);
    }
}
