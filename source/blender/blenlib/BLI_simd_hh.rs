//! Rust port of upstream Blender file `source/blender/blenlib/BLI_simd.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_simd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 201;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! SIMD capability flags and flush-to-zero control.
//! Omissions: sse2neon emulation and the aarch64 FPCR path (no stable
//! intrinsic); on aarch64 the scoped guards are no-ops. x86_64 uses
//! MXCSR via `core::arch` intrinsics.

pub const BLI_HAVE_SSE2: i32 = if cfg!(target_feature = "sse2") { 1 } else { 0 };
pub const BLI_HAVE_ARM_NEON: i32 = if cfg!(target_feature = "neon") { 1 } else { 0 };
pub const BLI_HAVE_SSE4: i32 = if cfg!(target_feature = "sse4.2") { 1 } else { 0 };

/// MXCSR bit 15: flush-to-zero. Bit 6: denormals-are-zero.
pub const MXCSR_FLUSH_TO_ZERO: u32 = 1 << 15;
pub const MXCSR_DENORMALS_ZERO: u32 = 1 << 6;

#[cfg(target_arch = "x86_64")]
fn get_csr() -> u32 {
    // SAFETY: reading MXCSR has no preconditions on x86_64.
    unsafe { core::arch::x86_64::_mm_getcsr() }
}
#[cfg(target_arch = "x86_64")]
fn set_csr(value: u32) {
    // SAFETY: MXCSR is a per-thread control register; the caller only
    // toggles FTZ/DAZ bits and restores the saved value on drop.
    unsafe { core::arch::x86_64::_mm_setcsr(value) }
}

/// `SIMD_SET_FLUSH_TO_ZERO`: enable FTZ+DAZ on this thread (x86_64).
pub fn simd_set_flush_to_zero() {
    #[cfg(target_arch = "x86_64")]
    set_csr(get_csr() | MXCSR_FLUSH_TO_ZERO | MXCSR_DENORMALS_ZERO);
}

/// Enable flush-to-zero/denormals-are-zero for the guard's lifetime,
/// then restore the previous MXCSR (upstream `ScopedFlushToZero`).
#[derive(Debug)]
pub struct ScopedFlushToZero {
    #[cfg(target_arch = "x86_64")]
    orig_csr: u32,
}
impl ScopedFlushToZero {
    pub fn new() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            let orig_csr = get_csr();
            simd_set_flush_to_zero();
            Self { orig_csr }
        }
        #[cfg(not(target_arch = "x86_64"))]
        Self {}
    }
}
impl Default for ScopedFlushToZero {
    fn default() -> Self { Self::new() }
}
impl Drop for ScopedFlushToZero {
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        set_csr(self.orig_csr);
    }
}

/// Disable FTZ/DAZ for the guard's lifetime, then restore
/// (upstream `ScopedNoFlushToZero`).
#[derive(Debug)]
pub struct ScopedNoFlushToZero {
    #[cfg(target_arch = "x86_64")]
    orig_csr: u32,
}
impl ScopedNoFlushToZero {
    pub fn new() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            let orig_csr = get_csr();
            set_csr(orig_csr & !(MXCSR_FLUSH_TO_ZERO | MXCSR_DENORMALS_ZERO));
            Self { orig_csr }
        }
        #[cfg(not(target_arch = "x86_64"))]
        Self {}
    }
}
impl Default for ScopedNoFlushToZero {
    fn default() -> Self { Self::new() }
}
impl Drop for ScopedNoFlushToZero {
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        set_csr(self.orig_csr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guards_restore() {
        #[cfg(target_arch = "x86_64")]
        {
            let before = get_csr();
            {
                let _g = ScopedFlushToZero::new();
                assert_eq!(get_csr() & MXCSR_FLUSH_TO_ZERO, MXCSR_FLUSH_TO_ZERO);
            }
            assert_eq!(get_csr(), before);
            {
                let _g = ScopedNoFlushToZero::new();
                assert_eq!(get_csr() & MXCSR_FLUSH_TO_ZERO, 0);
            }
            assert_eq!(get_csr(), before);
        }
        assert!(BLI_HAVE_SSE2 == 0 || BLI_HAVE_SSE2 == 1);
    }
}
