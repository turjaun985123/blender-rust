//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3.cpp`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btAxisSweep3.cpp";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Upstream .cpp only instantiates the two internal templates
/// (btAxisSweep3Internal<btAxisSweep3>, <bt32BitAxisSweep3>).
pub const INSTANTIATIONS: &[&str] = &["btAxisSweep3", "bt32BitAxisSweep3"];
pub fn instantiation_bits(name:&str)->Option<u32>{
    match name { "btAxisSweep3"=>Some(16), "bt32BitAxisSweep3"=>Some(32), _=>None } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn inst(){ assert_eq!(INSTANTIATIONS.len(),2);
   assert_eq!(instantiation_bits("bt32BitAxisSweep3"),Some(32)); } }
