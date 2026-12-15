//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btBroadphaseProxy.cpp`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btBroadphaseProxy.cpp";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

// Upstream .cpp is only the license header plus include of the header;
// all logic is inline in btBroadphaseProxy.h. This mirrors that: the
// translation unit contributes no symbols beyond re-exporting the types.
pub const HEADER: &str = "btBroadphaseProxy.h";
pub const INLINE_ONLY: bool = true;
#[cfg(test)] mod tests { use super::*;
 #[test] fn tu(){ assert!(INLINE_ONLY); assert_eq!(HEADER,"btBroadphaseProxy.h"); } }
