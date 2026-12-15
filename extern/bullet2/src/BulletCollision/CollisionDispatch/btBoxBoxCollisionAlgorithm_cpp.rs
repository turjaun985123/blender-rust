//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btBoxBoxCollisionAlgorithm.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btBoxBoxCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: manifold result plumbing (btManifoldResult refreshContactPoints) reduced to contact list; processCollision via box-box SAT detector and TOI=1.0 ported";

pub type Vec3=[f32;3];
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen2(a:Vec3)->f32{vdot(a,a)}
pub fn vlen(a:Vec3)->f32{vlen2(a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}

/// Box described by center, orthonormal axes and half extents.
#[derive(Clone,Copy,Debug)]
pub struct Obb{pub center:Vec3,pub axes:[Vec3;3],pub half:Vec3}
impl Obb{
 pub fn corner(&self,i:usize)->Vec3{let mut p=self.center;
   for k in 0..3{let s=if i>>k&1==1{1.0}else{-1.0};
     p=vadd(p,vscale(self.axes[k],s*self.half[k]));}p}
 pub fn project_radius(&self,axis:Vec3)->f32{
   (0..3).map(|k|self.half[k]*vdot(self.axes[k],axis).abs()).sum()}
}
#[derive(Clone,Copy,Debug)]
pub struct BoxContact{pub point:Vec3,pub normal:Vec3,pub depth:f32}
/// SAT over 15 axes; returns least-penetration axis if boxes overlap.
pub fn box_box_sat(a:&Obb,b:&Obb)->Option<(Vec3,f32)>{
  let d=vsub(b.center,a.center);
  let mut axes:Vec<Vec3>=Vec::new();
  axes.extend_from_slice(&a.axes);axes.extend_from_slice(&b.axes);
  for i in 0..3{for j in 0..3{
    let c=vcross(a.axes[i],b.axes[j]);
    if vlen2(c)>1e-6{axes.push(vnorm(c));}}}
  let (mut best_axis,mut best_depth)=(axes[0],f32::MAX);
  for axis in axes{
    let dist=vdot(d,axis).abs();
    let pen=a.project_radius(axis)+b.project_radius(axis)-dist;
    if pen<0.0{return None;}
    if pen<best_depth{best_depth=pen;
      best_axis=if vdot(d,axis)<0.0{vscale(axis,-1.0)}else{axis};}}
  Some((best_axis,best_depth))}
pub struct BtBoxBoxCollisionAlgorithmImpl{
  pub own_manifold:bool,pub manifold:Option<i64>,pub contacts:Vec<BoxContact>}
impl BtBoxBoxCollisionAlgorithmImpl{
 pub fn new(manifold:Option<i64>)->Self{
   Self{own_manifold:manifold.is_none(),manifold,contacts:Vec::new()}}
 pub fn process_collision(&mut self,a:&Obb,b:&Obb)->&[BoxContact]{
   self.contacts.clear();
   if let Some((normal,depth))=box_box_sat(a,b){
     // Contact point: midpoint of the two support points along normal.
     let support=|o:&Obb,dir:Vec3|{let mut p=o.center;
       for k in 0..3{let s=if vdot(o.axes[k],dir)>=0.0{1.0}else{-1.0};
         p=vadd(p,vscale(o.axes[k],s*o.half[k]));}p};
     let pa=support(a,normal);let pb=support(b,vscale(normal,-1.0));
     self.contacts.push(BoxContact{
       point:vscale(vadd(pa,pb),0.5),normal,depth});}
   &self.contacts}
 pub fn calculate_time_of_impact(&self,_a:&Obb,_b:&Obb)->f32{1.0}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn overlapping_boxes(){let id=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
   let a=Obb{center:[0.0;3],axes:id,half:[1.0;3]};
   let b=Obb{center:[1.5,0.0,0.0],axes:id,half:[1.0;3]};
   let (n,depth)=box_box_sat(&a,&b).unwrap();
   assert!(n[0]>0.99);assert!((depth-0.5).abs()<1e-5);
   let far=Obb{center:[5.0,0.0,0.0],axes:id,half:[1.0;3]};
   assert!(box_box_sat(&a,&far).is_none());}}
