//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btBoxBoxDetector.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btBoxBoxDetector.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3];
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen2(a:Vec3)->f32{vdot(a,a)}
pub fn vlen(a:Vec3)->f32{vlen2(a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}

pub struct BtBoxShapeRef{pub half_extents:Vec3}
/// btBoxBoxDetector declaration (bodies in the .cpp port).
pub struct BtBoxBoxDetector{pub box1_half:Vec3,pub box2_half:Vec3}
impl BtBoxBoxDetector{
 pub fn new(box1_half:Vec3,box2_half:Vec3)->Self{Self{box1_half,box2_half}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn decl(){let d=BtBoxBoxDetector::new([1.0;3],[2.0;3]);
   assert_eq!(d.box2_half,[2.0;3]);}}
