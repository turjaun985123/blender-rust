//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btSubSimplexConvexCast.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btSubSimplexConvexCast.cpp";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: exact btVoronoiSimplexSolver region reduction inside the cast replaced by segment/triangle closest-point reduction; penetration-depth variant not ported";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}

/// Convex shape as a support function in world space.
pub trait ConvexShape{fn support(&self,dir:Vec3)->Vec3;}
/// Sphere support shape, useful as a cast probe and in tests.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SphereShape{pub centre:Vec3,pub radius:Scalar}
impl ConvexShape for SphereShape{
 fn support(&self,dir:Vec3)->Vec3{self.centre+dir.normalized()*self.radius}}
/// Axis-aligned box support shape.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BoxShape{pub centre:Vec3,pub half_extents:Vec3}
impl ConvexShape for BoxShape{
 fn support(&self,dir:Vec3)->Vec3{self.centre+Vec3::new(
  if dir.x>=0.0{self.half_extents.x}else{-self.half_extents.x},
  if dir.y>=0.0{self.half_extents.y}else{-self.half_extents.y},
  if dir.z>=0.0{self.half_extents.z}else{-self.half_extents.z})}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CastResult{pub fraction:Scalar,pub normal:Vec3,pub hit_point:Vec3,
 pub iterations:u32}
/// Closest point to origin on segment/triangle simplex (sub-simplex
/// reduction used by the cast); returns point and barycentric weights.
fn closest_on_simplex(pts:&[Vec3])->(Vec3,Vec<Scalar>){
 match pts.len(){
  0=>(Vec3::ZERO,vec![]),
  1=>(pts[0],vec![1.0]),
  2=>{let ab=pts[1]-pts[0];let t=if ab.length2()>1e-12{
      clamp(-pts[0].dot(ab)/ab.length2(),0.0,1.0)}else{0.0};
     (pts[0]+ab*t,vec![1.0-t,t])}
  _=>{ // triangle: project origin onto plane, clamp barycentrics
     let (a,b,c)=(pts[0],pts[1],pts[2]);
     let n=(b-a).cross(c-a);let nn=n.length2();
     if nn<1e-12{return closest_on_simplex(&pts[..2]);}
     let p=a+n*(-a.dot(n)/nn);
     let v0=b-a;let v1=c-a;let v2=p-a;
     let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
     let d20=v2.dot(v0);let d21=v2.dot(v1);
     let denom=d00*d11-d01*d01;
     let mut w=[1.0,0.0,0.0];
     if denom.abs()>1e-12{let v=(d11*d20-d01*d21)/denom;
      let u=(d00*d21-d01*d20)/denom;w=[1.0-v-u,v,u];}
     if w.iter().all(|&x|x>=-1e-9){return (p,w.to_vec());}
     // outside: best edge wins
     let mut best:Option<(Vec3,Vec<Scalar>)>=None;let mut bd=Scalar::INFINITY;
     for (i,j) in[(0usize,1usize),(1,2),(2,0)]{
      let (pt,ew)=closest_on_simplex(&[pts[i],pts[j]]);
      if pt.length2()<bd{bd=pt.length2();let mut full=vec![0.0;3];
       full[i]=ew[0];full[j]=ew[1];best=Some((pt,full));}}
     best.unwrap()}}}
/// btSubSimplexConvexCast::calcTimeOfImpact: sweep shape A (given by its
/// support fn at the start pose, translated by `lin_vel` over [0,1])
/// against static shape B. GJK-style iteration on the Minkowski
/// difference with lambda advancing along the sweep.
pub fn calc_time_of_impact<A:ConvexShape,B:ConvexShape>(
 a:&A,b:&B,lin_vel:Vec3,max_iterations:u32)->Option<CastResult>{
 if lin_vel.length2()<1e-12{return None;}
 let support=|dir:Vec3,lambda:Scalar|->(Vec3,Vec3){
  let pa=a.support(dir)+lin_vel*lambda;let qb=b.support(-dir);(pa,qb)};
 let mut lambda:Scalar=0.0;
 let mut normal=(-lin_vel).normalized();
 let mut simplex:Vec<(Vec3,Vec3,Vec3)>=Vec::new(); // (w,p,q)
 for iter in 0..max_iterations.max(1){
  let dir=-normal;
  let (p,q)=support(dir,lambda);let w=p-q;
  let dist=w.dot(normal);
  // Advance lambda by the separating-plane distance along the sweep.
  let denom=lin_vel.dot(normal);
  if dist>0.0{
   if denom>=-1e-12{return None;} // moving away / parallel, separated
   let step=-dist/denom;
   if step<=0.0{return None;}
   lambda+=step;
   if lambda>1.0{return None;}
   simplex.clear();
   let (p,q)=support(dir,lambda);simplex.push((p-q,p,q));
  }else if simplex.iter().all(|(sw,_,_)|(*sw-w).length2()>1e-10){
   simplex.push((w,p,q));
  }
  let ws:Vec<Vec3>=simplex.iter().map(|s|s.0).collect();
  let (closest,weights)=closest_on_simplex(&ws);
  // Reduce to vertices with non-negligible weight.
  let mut kept=Vec::new();
  for (s,&wt) in simplex.iter().zip(&weights){if wt>1e-9{kept.push(*s);}}
  if !kept.is_empty(){simplex=kept;}
  if closest.length()<1e-7{
   let mut hit=Vec3::ZERO;
   for (s,&wt) in simplex.iter().zip(&weights){hit+=s.2*wt;}
   return Some(CastResult{fraction:lambda,normal,hit_point:hit,
    iterations:iter+1});}
  let new_normal=closest.normalized();
  if (new_normal-normal).length2()<1e-12&&dist<=0.0{
   // Converged with a separating plane: contact at current lambda.
   let mut hit=Vec3::ZERO;
   for (s,&wt) in simplex.iter().zip(&weights){hit+=s.2*wt;}
   return Some(CastResult{fraction:lambda,normal,hit_point:hit,
    iterations:iter+1});}
  normal=new_normal;
  if simplex.len()>=4{simplex.remove(0);}}
 None}
#[cfg(test)]mod tests{use super::*;
 #[test]fn sphere_hits_box(){let a=SphereShape{centre:Vec3::new(-5.0,0.0,0.0),radius:1.0};
  let b=BoxShape{centre:Vec3::ZERO,half_extents:Vec3::new(1.0,1.0,1.0)};
  let r=calc_time_of_impact(&a,&b,Vec3::new(10.0,0.0,0.0),64).unwrap();
  assert!((r.fraction-0.3).abs()<0.02,"{}",r.fraction);
  assert!(r.normal.x<-0.9);}
 #[test]fn miss_returns_none(){let a=SphereShape{centre:Vec3::new(-5.0,5.0,0.0),radius:0.5};
  let b=BoxShape{centre:Vec3::ZERO,half_extents:Vec3::new(1.0,1.0,1.0)};
  assert!(calc_time_of_impact(&a,&b,Vec3::new(10.0,0.0,0.0),64).is_none());}
 #[test]fn stationary_none(){let a=SphereShape{centre:Vec3::ZERO,radius:1.0};
  assert!(calc_time_of_impact(&a,&a,Vec3::ZERO,8).is_none());}}
