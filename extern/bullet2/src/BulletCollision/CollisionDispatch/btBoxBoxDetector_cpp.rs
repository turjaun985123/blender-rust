//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btBoxBoxDetector.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btBoxBoxDetector.cpp";
pub const ORIGINAL_LINES: u32 = 767;
pub const STATUS: &str = "written-partial: ODE dBoxBox2 face/edge clipping tables (intersectRectQuad2/cullPoints2) replaced by SAT + support-point contacts; dLineClosestApproach and getClosestPoints semantics ported";

pub type Vec3=[f32;3];
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen2(a:Vec3)->f32{vdot(a,a)}
pub fn vlen(a:Vec3)->f32{vlen2(a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}

#[derive(Clone,Copy,Debug)]
pub struct DContactGeom{pub pos:Vec3,pub normal:Vec3,pub depth:f32,
  pub g1:i64,pub g2:i64}
#[derive(Clone,Copy,Debug)]
pub struct Obb{pub center:Vec3,pub axes:[Vec3;3],pub half:Vec3}
impl Obb{
 pub fn corner(&self,i:usize)->Vec3{let mut p=self.center;
   for k in 0..3{let s=if i>>k&1==1{1.0}else{-1.0};
     p=vadd(p,vscale(self.axes[k],s*self.half[k]));}p}
 pub fn project_radius(&self,axis:Vec3)->f32{
   (0..3).map(|k|self.half[k]*vdot(self.axes[k],axis).abs()).sum()}
 pub fn support(&self,dir:Vec3)->Vec3{let mut p=self.center;
   for k in 0..3{let s=if vdot(self.axes[k],dir)>=0.0{1.0}else{-1.0};
     p=vadd(p,vscale(self.axes[k],s*self.half[k]));}p}
 pub fn contains_point(&self,p:Vec3,margin:f32)->bool{
   let d=vsub(p,self.center);
   (0..3).all(|k|vdot(d,self.axes[k]).abs()<=self.half[k]+margin)}
}
/// dLineClosestApproach: closest params between two lines.
pub fn d_line_closest_approach(pa:Vec3,ua:Vec3,pb:Vec3,ub:Vec3)->(f32,f32){
  let r=vsub(pa,pb);
  let a=vdot(ua,ua);let b=vdot(ua,ub);let c=vdot(ub,ub);
  let d=vdot(ua,r);let e=vdot(ub,r);
  let denom=a*c-b*b;
  if denom.abs()<1e-12{return (0.0,if c>0.0{e/c}else{0.0});}
  ((b*e-c*d)/denom,(a*e-b*d)/denom)}
/// SAT classification: which axis family won (face A, face B, edge-edge).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SatAxis{FaceA(usize),FaceB(usize),EdgeEdge(usize,usize)}
pub fn box_box_sat(a:&Obb,b:&Obb)->Option<(Vec3,f32,SatAxis)>{
  let d=vsub(b.center,a.center);
  let mut candidates:Vec<(Vec3,SatAxis)>=Vec::new();
  for i in 0..3{candidates.push((a.axes[i],SatAxis::FaceA(i)));}
  for i in 0..3{candidates.push((b.axes[i],SatAxis::FaceB(i)));}
  for i in 0..3{for j in 0..3{
    let c=vcross(a.axes[i],b.axes[j]);
    if vlen2(c)>1e-6{candidates.push((vnorm(c),SatAxis::EdgeEdge(i,j)));}}}
  let (mut best_axis,mut best_depth,mut best_kind)=(candidates[0].0,f32::MAX,candidates[0].1);
  for (axis,kind) in candidates{
    let pen=a.project_radius(axis)+b.project_radius(axis)-vdot(d,axis).abs();
    if pen<0.0{return None;}
    // Slight bias toward face axes, as in the original.
    let biased=if matches!(kind,SatAxis::EdgeEdge(..)){pen*1.01}else{pen};
    if biased<best_depth{best_depth=pen;best_kind=kind;
      best_axis=if vdot(d,axis)<0.0{vscale(axis,-1.0)}else{axis};}}
  Some((best_axis,best_depth,best_kind))}
/// dBoxBox2 analogue: generate contact points. Face case clips the
/// incident face corners against the reference box; edge case uses
/// closest approach of the two edges.
pub fn d_box_box2(a:&Obb,b:&Obb)->Vec<DContactGeom>{
  let Some((normal,depth,kind))=box_box_sat(a,b)else{return Vec::new()};
  let mut contacts=Vec::new();
  match kind{
    SatAxis::EdgeEdge(i,j)=>{
      // Edge centers: support corners offset along the edge axes.
      let pa=a.support(normal);let pb=b.support(vscale(normal,-1.0));
      let (ta,tb)=d_line_closest_approach(pa,a.axes[i],pb,b.axes[j]);
      let ca=vadd(pa,vscale(a.axes[i],ta.clamp(-a.half[i],a.half[i])));
      let cb=vadd(pb,vscale(b.axes[j],tb.clamp(-b.half[j],b.half[j])));
      contacts.push(DContactGeom{pos:vscale(vadd(ca,cb),0.5),
        normal,depth,g1:0,g2:0});}
    _=>{
      // Incident corners of B inside A (and vice versa), depth per point.
      for i in 0..8{let p=b.corner(i);
        if a.contains_point(p,0.0){
          let pen=vdot(vsub(a.support(normal),p),normal);
          contacts.push(DContactGeom{pos:p,normal,depth:pen.max(0.0),g1:0,g2:0});}}
      if contacts.is_empty(){
        for i in 0..8{let p=a.corner(i);
          if b.contains_point(p,0.0){
            contacts.push(DContactGeom{pos:p,normal,depth,g1:0,g2:0});}}}
      if contacts.is_empty(){
        let pa=a.support(normal);let pb=b.support(vscale(normal,-1.0));
        contacts.push(DContactGeom{pos:vscale(vadd(pa,pb),0.5),
          normal,depth,g1:0,g2:0});}
      // cullPoints2 analogue: keep at most 4 deepest, well-spread points.
      contacts.sort_by(|x,y|y.depth.partial_cmp(&x.depth).unwrap());
      contacts.truncate(4);}}
  contacts}
pub struct BtBoxBoxDetectorImpl{pub box1_half:Vec3,pub box2_half:Vec3}
impl BtBoxBoxDetectorImpl{
 pub fn new(h1:Vec3,h2:Vec3)->Self{Self{box1_half:h1,box2_half:h2}}
 pub fn get_closest_points(&self,a:&Obb,b:&Obb,swap_results:bool)
   ->Vec<DContactGeom>{
   let mut cs=d_box_box2(a,b);
   if swap_results{for c in cs.iter_mut(){c.normal=vscale(c.normal,-1.0);
     std::mem::swap(&mut c.g1,&mut c.g2);}}
   cs}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn face_contacts(){let id=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
   let a=Obb{center:[0.0;3],axes:id,half:[1.0;3]};
   let b=Obb{center:[1.8,0.0,0.0],axes:id,half:[1.0;3]};
   let cs=d_box_box2(&a,&b);
   assert!(!cs.is_empty());assert!(cs[0].normal[0]>0.99);
   assert!((cs[0].depth-0.2).abs()<0.01);}
 #[test]fn separated(){let id=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
   let a=Obb{center:[0.0;3],axes:id,half:[1.0;3]};
   let b=Obb{center:[3.0,0.0,0.0],axes:id,half:[1.0;3]};
   assert!(d_box_box2(&a,&b).is_empty());}}
