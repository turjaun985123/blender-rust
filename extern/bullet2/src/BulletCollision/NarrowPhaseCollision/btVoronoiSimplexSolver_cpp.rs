//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btVoronoiSimplexSolver.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btVoronoiSimplexSolver.cpp";
pub const ORIGINAL_LINES: u32 = 577;
pub const STATUS: &str = "written-partial: Voronoi-region case analysis replaced by equivalent closest-feature enumeration over segment/triangle/tetrahedron subsets; degenerate-simplex backup heuristics simplified";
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

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SimplexVertex{pub w:Vec3,pub p:Vec3,pub q:Vec3}
/// Closest point to origin on a segment, with barycentric weights
/// (closestPtPointSegment).
pub fn closest_pt_segment(a:Vec3,b:Vec3)->(Vec3,[Scalar;2]){
 let ab=b-a;let d=ab.length2();
 let t=if d>1e-12{clamp(-a.dot(ab)/d,0.0,1.0)}else{0.0};
 (a+ab*t,[1.0-t,t])}
/// Closest point to origin on a triangle (closestPtPointTriangle):
/// plane projection when inside, otherwise the best edge.
pub fn closest_pt_triangle(a:Vec3,b:Vec3,c:Vec3)->(Vec3,[Scalar;3]){
 let n=(b-a).cross(c-a);let nn=n.length2();
 if nn>1e-12{
  let p=a+n*(-a.dot(n)/nn);
  let v0=b-a;let v1=c-a;let v2=p-a;
  let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
  let d20=v2.dot(v0);let d21=v2.dot(v1);let denom=d00*d11-d01*d01;
  if denom.abs()>1e-12{let v=(d11*d20-d01*d21)/denom;
   let u=(d00*d21-d01*d20)/denom;let w=[1.0-v-u,v,u];
   if w.iter().all(|&x|x>=-1e-9){return (p,w);}}}
 let mut best=(a,[1.0,0.0,0.0]);let mut bd=a.length2();
 for (i,j) in[(0usize,1usize),(1,2),(2,0)]{
  let pts=[a,b,c];let (pt,ew)=closest_pt_segment(pts[i],pts[j]);
  if pt.length2()<bd{bd=pt.length2();let mut w=[0.0;3];w[i]=ew[0];w[j]=ew[1];
   best=(pt,w);}}
 best}
/// Barycentric coordinates of the origin w.r.t. a tetrahedron; None when
/// degenerate. All-nonnegative means the origin is inside.
pub fn tetra_barycentric(a:Vec3,b:Vec3,c:Vec3,d:Vec3)->Option<[Scalar;4]>{
 // Solve origin = a + u(b-a) + v(c-a) + w(d-a) via Cramer's rule.
 let e0=b-a;let e1=c-a;let e2=d-a;let rhs=-a;
 let det=e0.dot(e1.cross(e2));if det.abs()<1e-12{return None;}
 let u=rhs.dot(e1.cross(e2))/det;
 let v=e0.dot(rhs.cross(e2))/det;
 let w=e0.dot(e1.cross(rhs))/det;
 Some([1.0-u-v-w,u,v,w])}
/// Closest point to origin on a tetrahedron: origin itself when inside,
/// otherwise the best of its four triangular faces.
pub fn closest_pt_tetrahedron(p:[Vec3;4])->(Vec3,[Scalar;4]){
 if let Some(w)=tetra_barycentric(p[0],p[1],p[2],p[3]){
  if w.iter().all(|&x|x>=-1e-9){return (Vec3::ZERO,w);}}
 let mut best=(p[0],[1.0,0.0,0.0,0.0]);let mut bd=p[0].length2();
 for f in[[0usize,1,2],[0,1,3],[0,2,3],[1,2,3]]{
  let (pt,ew)=closest_pt_triangle(p[f[0]],p[f[1]],p[f[2]]);
  if pt.length2()<bd{bd=pt.length2();let mut w=[0.0;4];
   for k in 0..3{w[f[k]]=ew[k];}best=(pt,w);}}
 best}
/// btVoronoiSimplexSolver: maintains the simplex, reduces it to the
/// feature closest to the origin, and caches that closest point.
#[derive(Clone,Debug,PartialEq)]
pub struct VoronoiSimplexSolver{pub vertices:Vec<SimplexVertex>,
 pub barycentric:Vec<Scalar>,pub cached_v:Vec3,pub cached_valid:bool,
 pub needs_update:bool,pub last_w:Vec3}
impl Default for VoronoiSimplexSolver{fn default()->Self{Self::new()}}
impl VoronoiSimplexSolver{
 pub fn new()->Self{Self{vertices:Vec::new(),barycentric:Vec::new(),
  cached_v:Vec3::ZERO,cached_valid:false,needs_update:false,last_w:Vec3::ZERO}}
 pub fn reset(&mut self){self.vertices.clear();self.barycentric.clear();
  self.cached_valid=false;self.needs_update=false;}
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn empty_simplex(&self)->bool{self.vertices.is_empty()}
 pub fn full_simplex(&self)->bool{self.vertices.len()>=4}
 pub fn max_vertex(&self)->Scalar{self.vertices.iter()
  .map(|v|v.w.length2()).fold(0.0,Scalar::max).sqrt()}
 pub fn in_simplex(&self,w:Vec3)->bool{
  self.vertices.iter().any(|v|(v.w-w).length2()<1e-10)}
 pub fn add_vertex(&mut self,w:Vec3,p:Vec3,q:Vec3){self.last_w=w;
  if self.vertices.len()<4{self.vertices.push(SimplexVertex{w,p,q});
   self.needs_update=true;self.cached_valid=false;}}
 /// Reduce to the closest feature; writes closest point to `v`.
 /// Returns false only for an empty simplex.
 pub fn closest(&mut self,v:&mut Vec3)->bool{
  if self.vertices.is_empty(){*v=Vec3::ZERO;return false;}
  if self.cached_valid&&!self.needs_update{*v=self.cached_v;return true;}
  let ws:Vec<Vec3>=self.vertices.iter().map(|x|x.w).collect();
  let (point,weights):(Vec3,Vec<Scalar>)=match ws.len(){
   1=>(ws[0],vec![1.0]),
   2=>{let (p,w)=closest_pt_segment(ws[0],ws[1]);(p,w.to_vec())}
   3=>{let (p,w)=closest_pt_triangle(ws[0],ws[1],ws[2]);(p,w.to_vec())}
   _=>{let (p,w)=closest_pt_tetrahedron([ws[0],ws[1],ws[2],ws[3]]);
       (p,w.to_vec())}};
  // Reduce: drop vertices whose weight vanished (origin-inside keeps all).
  if point.length2()>1e-14{
   let mut kept_v=Vec::new();let mut kept_w=Vec::new();
   for (vt,&wt) in self.vertices.iter().zip(&weights){
    if wt>1e-9{kept_v.push(*vt);kept_w.push(wt);}}
   if !kept_v.is_empty(){self.vertices=kept_v;self.barycentric=kept_w;}
   else{self.barycentric=weights;}
  }else{self.barycentric=weights;}
  let sum:Scalar=self.barycentric.iter().sum();
  if sum.abs()>1e-12{for w in self.barycentric.iter_mut(){*w/=sum;}}
  *v=point;self.cached_v=point;self.cached_valid=true;
  self.needs_update=false;true}
 pub fn backup_closest(&mut self,v:&mut Vec3){
  self.cached_valid=false;self.needs_update=true;let _=self.closest(v);}
 pub fn compute_points(&self,p1:&mut Vec3,p2:&mut Vec3){
  let mut a=Vec3::ZERO;let mut b=Vec3::ZERO;
  for (vt,&w) in self.vertices.iter().zip(&self.barycentric){
   a+=vt.p*w;b+=vt.q*w;}
  *p1=a;*p2=b;}
 /// Squared distance from origin to the simplex (after closest()).
 pub fn closest_distance2(&mut self)->Scalar{let mut v=Vec3::ZERO;
  if self.closest(&mut v){v.length2()}else{Scalar::INFINITY}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn segment_closest(){let (p,w)=closest_pt_segment(
   Vec3::new(-1.0,1.0,0.0),Vec3::new(1.0,1.0,0.0));
  assert!((p.y-1.0).abs()<1e-9&&p.x.abs()<1e-9);
  assert!((w[0]-0.5).abs()<1e-9);}
 #[test]fn origin_inside_tetra(){let mut s=VoronoiSimplexSolver::new();
  for w in[Vec3::new(1.0,1.0,1.0),Vec3::new(1.0,-1.0,-1.0),
   Vec3::new(-1.0,1.0,-1.0),Vec3::new(-1.0,-1.0,1.0)]{
   s.add_vertex(w,w,Vec3::ZERO);}
  let mut v=Vec3::ZERO;assert!(s.closest(&mut v));
  assert!(v.length()<1e-9);assert!(s.full_simplex());}
 #[test]fn reduction_drops_far_vertex(){let mut s=VoronoiSimplexSolver::new();
  s.add_vertex(Vec3::new(1.0,0.0,0.0),Vec3::ZERO,Vec3::ZERO);
  s.add_vertex(Vec3::new(0.0,5.0,0.0),Vec3::ZERO,Vec3::ZERO);
  let mut v=Vec3::ZERO;s.closest(&mut v);
  assert!(v.length()<1.01);assert_eq!(s.num_vertices(),1);}
 #[test]fn witness_points(){let mut s=VoronoiSimplexSolver::new();
  s.add_vertex(Vec3::new(2.0,0.0,0.0),Vec3::new(3.0,0.0,0.0),Vec3::new(1.0,0.0,0.0));
  let mut v=Vec3::ZERO;s.closest(&mut v);
  let (mut p,mut q)=(Vec3::ZERO,Vec3::ZERO);s.compute_points(&mut p,&mut q);
  assert_eq!(p.x,3.0);assert_eq!(q.x,1.0);}}
