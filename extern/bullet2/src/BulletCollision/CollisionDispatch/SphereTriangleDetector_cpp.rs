//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/SphereTriangleDetector.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/SphereTriangleDetector.cpp";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: debug-draw output and transform plumbing of getClosestPoints not ported; collide/pointInTriangle/facecontains/segment distance ported";

pub type Vec3=[f32;3];
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen2(a:Vec3)->f32{vdot(a,a)}
pub fn vlen(a:Vec3)->f32{vlen2(a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}

/// Closest point on segment ab to p; returns (point, squared distance).
pub fn segment_sqr_distance(a:Vec3,b:Vec3,p:Vec3)->(Vec3,f32){
  let ab=vsub(b,a);let t=if vlen2(ab)>1e-12{
    (vdot(vsub(p,a),ab)/vlen2(ab)).clamp(0.0,1.0)}else{0.0};
  let q=vadd(a,vscale(ab,t));(q,vlen2(vsub(p,q)))}
pub fn point_in_triangle(vertices:[Vec3;3],normal:Vec3,p:Vec3)->bool{
  // Same-side test against each edge, oriented by the face normal.
  for i in 0..3{let a=vertices[i];let b=vertices[(i+1)%3];
    if vdot(vcross(vsub(b,a),vsub(p,a)),normal)<-1e-9{return false;}}true}
pub fn face_contains(p:Vec3,vertices:[Vec3;3],normal:Vec3)->bool{
  point_in_triangle(vertices,normal,p)}
/// Closest point on triangle to p (Ericson region tests).
pub fn closest_point_triangle(p:Vec3,v:[Vec3;3])->Vec3{
  let (a,b,c)=(v[0],v[1],v[2]);
  let ab=vsub(b,a);let ac=vsub(c,a);let ap=vsub(p,a);
  let d1=vdot(ab,ap);let d2=vdot(ac,ap);
  if d1<=0.0&&d2<=0.0{return a;}
  let bp=vsub(p,b);let d3=vdot(ab,bp);let d4=vdot(ac,bp);
  if d3>=0.0&&d4<=d3{return b;}
  let vc=d1*d4-d3*d2;
  if vc<=0.0&&d1>=0.0&&d3<=0.0{
    return vadd(a,vscale(ab,d1/(d1-d3)));}
  let cp=vsub(p,c);let d5=vdot(ab,cp);let d6=vdot(ac,cp);
  if d6>=0.0&&d5<=d6{return c;}
  let vb=d5*d2-d1*d6;
  if vb<=0.0&&d2>=0.0&&d6<=0.0{
    return vadd(a,vscale(ac,d2/(d2-d6)));}
  let va=d3*d6-d5*d4;
  if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{
    let w=(d4-d3)/((d4-d3)+(d5-d6));
    return vadd(b,vscale(vsub(c,b),w));}
  let denom=1.0/(va+vb+vc);
  vadd(a,vadd(vscale(ab,vb*denom),vscale(ac,vc*denom)))}
pub struct SphereTriangleDetectorImpl{
  pub sphere_radius:f32,pub triangle:[Vec3;3],
  pub contact_breaking_threshold:f32}
#[derive(Clone,Copy,Debug)]
pub struct ClosestPointResult{pub point_on_triangle:Vec3,
  pub point_on_sphere:Vec3,pub normal:Vec3,pub depth:f32}
impl SphereTriangleDetectorImpl{
 pub fn new(radius:f32,triangle:[Vec3;3],threshold:f32)->Self{
   Self{sphere_radius:radius,triangle,contact_breaking_threshold:threshold}}
 /// collide(): true if sphere (center, radius) touches triangle within
 /// threshold; fills contact point, normal (triangle->sphere) and depth.
 pub fn collide(&self,sphere_center:Vec3)->Option<ClosestPointResult>{
   let closest=closest_point_triangle(sphere_center,self.triangle);
   let delta=vsub(sphere_center,closest);let dist=vlen(delta);
   let reach=self.sphere_radius+self.contact_breaking_threshold;
   if dist>reach{return None;}
   let face_n=vnorm(vcross(vsub(self.triangle[1],self.triangle[0]),
                           vsub(self.triangle[2],self.triangle[0])));
   let normal=if dist>1e-9{vscale(delta,1.0/dist)}
     else if vdot(vsub(sphere_center,self.triangle[0]),face_n)>=0.0{face_n}
     else{vscale(face_n,-1.0)};
   Some(ClosestPointResult{point_on_triangle:closest,
     point_on_sphere:vsub(sphere_center,vscale(normal,self.sphere_radius)),
     normal,depth:self.sphere_radius-dist})}
 pub fn get_closest_points(&self,sphere_center:Vec3,swap_results:bool)
   ->Option<ClosestPointResult>{
   let mut r=self.collide(sphere_center)?;
   if swap_results{std::mem::swap(&mut r.point_on_triangle,&mut r.point_on_sphere);
     r.normal=vscale(r.normal,-1.0);}
   Some(r)}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn sphere_hits_face(){let d=SphereTriangleDetectorImpl::new(0.5,
   [[-1.0,-1.0,0.0],[1.0,-1.0,0.0],[0.0,1.0,0.0]],0.0);
   let r=d.collide([0.0,0.0,0.4]).unwrap();
   assert!((r.depth-0.1).abs()<1e-5);assert!(r.normal[2]>0.99);
   assert!(d.collide([0.0,0.0,2.0]).is_none());}
 #[test]fn edge_closest(){let (q,d2)=segment_sqr_distance(
   [0.0;3],[2.0,0.0,0.0],[1.0,3.0,0.0]);
   assert_eq!(q,[1.0,0.0,0.0]);assert_eq!(d2,9.0);}}
