//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btCollisionAlgorithm.cpp`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

/// Upstream .cpp defines only the (empty) destructor / vtable anchor.
pub struct BtCollisionAlgorithmBase { pub construction_dispatcher:u64 }
impl BtCollisionAlgorithmBase {
    pub fn new(dispatcher:u64)->Self{ Self{construction_dispatcher:dispatcher} }
    /// Default calculateTimeOfImpact: no impact within the step.
    pub fn calculate_time_of_impact(&self)->f64{ 1.0 }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn base(){ assert_eq!(BtCollisionAlgorithmBase::new(1).calculate_time_of_impact(),1.0); } }
