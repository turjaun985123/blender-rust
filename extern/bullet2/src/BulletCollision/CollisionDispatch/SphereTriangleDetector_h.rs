//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/SphereTriangleDetector.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/SphereTriangleDetector.h";
pub const ORIGINAL_LINES: u32 = 43;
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

pub struct BtSphereShapeRef{pub radius:f32}
pub struct BtTriangleShapeRef{pub vertices:[Vec3;3]}
/// SphereTriangleDetector declaration (bodies in the .cpp port).
pub struct SphereTriangleDetector{
  pub sphere_radius:f32,pub triangle:[Vec3;3],
  pub contact_breaking_threshold:f32}
impl SphereTriangleDetector{
 pub fn new(sphere_radius:f32,triangle:[Vec3;3],threshold:f32)->Self{
   Self{sphere_radius,triangle,contact_breaking_threshold:threshold}}
 pub fn triangle_normal(&self)->Vec3{
   vnorm(vcross(vsub(self.triangle[1],self.triangle[0]),
                vsub(self.triangle[2],self.triangle[0])))}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn normal(){let d=SphereTriangleDetector::new(1.0,
   [[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],0.02);
   assert!((d.triangle_normal()[2]-1.0).abs()<1e-6);}}
