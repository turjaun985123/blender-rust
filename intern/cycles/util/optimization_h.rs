//! Rust conversion of upstream Blender file `intern/cycles/util/optimization.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/optimization.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// Kernel SIMD feature selection, mirroring the preprocessor logic.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct KernelFeatures{
 pub sse:bool,pub sse2:bool,pub sse3:bool,pub sse42:bool,pub neon:bool,pub avx2_kernel:bool}
pub const fn kernel_features()->KernelFeatures{
 #[cfg(target_arch="x86_64")] { KernelFeatures{sse:true,sse2:true,sse3:true,sse42:true,neon:false,avx2_kernel:cfg!(feature="kernel_avx2")} }
 #[cfg(target_arch="aarch64")] { KernelFeatures{sse:true,sse2:true,sse3:true,sse42:true,neon:true,avx2_kernel:false} }
 #[cfg(not(any(target_arch="x86_64",target_arch="aarch64")))] { KernelFeatures{sse:false,sse2:false,sse3:false,sse42:false,neon:false,avx2_kernel:false} } }
pub const KERNEL_SSE42:bool=kernel_features().sse42;
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let f=kernel_features();assert_eq!(f.sse,f.sse42);}}
