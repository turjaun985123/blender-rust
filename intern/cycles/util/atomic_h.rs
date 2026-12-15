//! Rust port of upstream Blender file `intern/cycles/util/atomic.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/atomic.h";
pub const ORIGINAL_LINES: u32 = 369;
pub const STATUS: &str = "written-partial: CUDA/HIP/Metal/oneAPI device atomics and barriers represented by host std::sync::atomic equivalents";

//! Atomic helpers. Host path uses std atomics; GPU variants upstream map to
//! the same operations with relaxed ordering, noted per function.
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
const RELAXED: Ordering = Ordering::Relaxed;
/// Float atomic add returning the new value (CAS loop; no AtomicF32 in std).
pub fn atomic_add_and_fetch_float(p: &AtomicU32, x: f32) -> f32 {
    let mut cur = p.load(RELAXED);
    loop {
        let new = f32::from_bits(cur) + x;
        match p.compare_exchange_weak(cur, new.to_bits(), RELAXED, RELAXED) {
            Ok(_) => return new,
            Err(v) => cur = v,
        }
    }
}
/// Returns previous value; swap happened iff it equals `old_val`.
/// Bitwise compare, like the CUDA atomicCAS version.
pub fn atomic_compare_and_swap_float(p: &AtomicU32, old_val: f32, new_val: f32) -> f32 {
    match p.compare_exchange(old_val.to_bits(), new_val.to_bits(), RELAXED, RELAXED) {
        Ok(prev) => f32::from_bits(prev),
        Err(prev) => f32::from_bits(prev),
    }
}
pub fn atomic_fetch_and_add_uint32(p: &AtomicU32, x: u32) -> u32 { p.fetch_add(x, RELAXED) }
pub fn atomic_fetch_and_sub_uint32(p: &AtomicU32, x: u32) -> u32 { p.fetch_sub(x, RELAXED) }
pub fn atomic_fetch_and_inc_uint32(p: &AtomicU32) -> u32 { p.fetch_add(1, RELAXED) }
pub fn atomic_fetch_and_dec_uint32(p: &AtomicU32) -> u32 { p.fetch_sub(1, RELAXED) }
pub fn atomic_fetch_and_or_uint32(p: &AtomicU32, x: u32) -> u32 { p.fetch_or(x, RELAXED) }
pub fn atomic_fetch_and_add_int32(p: &AtomicI32, x: i32) -> i32 { p.fetch_add(x, RELAXED) }
pub fn atomic_fetch_and_sub_int32(p: &AtomicI32, x: i32) -> i32 { p.fetch_sub(x, RELAXED) }
pub fn atomic_fetch_and_inc_int32(p: &AtomicI32) -> i32 { p.fetch_add(1, RELAXED) }
pub fn atomic_fetch_and_dec_int32(p: &AtomicI32) -> i32 { p.fetch_sub(1, RELAXED) }
pub fn atomic_fetch_and_or_int32(p: &AtomicI32, x: i32) -> i32 { p.fetch_or(x, RELAXED) }
/// Shared/local-memory variants alias the global ones except on oneAPI.
pub fn atomic_fetch_and_add_uint32_shared(p: &AtomicU32, x: u32) -> u32 {
    atomic_fetch_and_add_uint32(p, x)
}
pub fn atomic_store_local(p: &AtomicI32, x: i32) { p.store(x, RELAXED); }
pub fn atomic_load_local(p: &AtomicI32) -> i32 { p.load(RELAXED) }
pub fn atomic_store(p: &AtomicI32, x: i32) { p.store(x, RELAXED); }
pub fn atomic_fetch(p: &AtomicI32) -> i32 { p.load(RELAXED) }
/// Host: no local-memory fence / barrier (CCL_LOCAL_MEM_FENCE is 0, ccl_barrier a no-op).
pub const CCL_LOCAL_MEM_FENCE: u32 = 0;
pub fn ccl_barrier(_flags: u32) {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ops() {
        let f = AtomicU32::new(1.5f32.to_bits());
        assert_eq!(atomic_add_and_fetch_float(&f, 0.5), 2.0);
        assert_eq!(atomic_compare_and_swap_float(&f, 2.0, 3.0), 2.0);
        assert_eq!(atomic_compare_and_swap_float(&f, 2.0, 4.0), 3.0);
        let u = AtomicU32::new(5);
        assert_eq!(atomic_fetch_and_inc_uint32(&u), 5);
        assert_eq!(atomic_fetch_and_or_uint32(&u, 8), 6);
        assert_eq!(u.load(RELAXED), 14);
    }
}
