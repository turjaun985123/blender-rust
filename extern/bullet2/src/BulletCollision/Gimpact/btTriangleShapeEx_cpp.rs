//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btTriangleShapeEx.cpp` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btTriangleShapeEx.cpp";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written-partial: full SAT/clip contact generation against btManifoldResult not ported; overlap, clipping and contact-point generation ported";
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
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_points(p:&[Vec3])->Self{let mut a=Self{min:Vec3::new(f64::INFINITY,f64::INFINITY,f64::INFINITY),
  max:Vec3::new(f64::NEG_INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY)};
  for &q in p{a=a.merged_point(q);} if p.is_empty(){Self{min:Vec3::ZERO,max:Vec3::ZERO}}else{a}}
 pub fn merged_point(self,p:Vec3)->Self{Self{min:self.min.min(p),max:self.max.max(p)}}
 pub fn merged(self,o:Self)->Self{Self{min:self.min.min(o.min),max:self.max.max(o.max)}}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&o.min.x<=self.max.x&&
  self.min.y<=o.max.y&&o.min.y<=self.max.y&&self.min.z<=o.max.z&&o.min.z<=self.max.z}
 pub fn contains(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&
  p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn extents(self)->Vec3{self.max-self.min}
 pub fn surface_area(self)->Scalar{let e=self.extents();2.0*(e.x*e.y+e.y*e.z+e.z*e.x).max(0.0)}
 pub fn expanded(self,m:Scalar)->Self{let d=Vec3::new(m,m,m);Self{min:self.min-d,max:self.max+d}}
 pub fn ray_hit(self,from:Vec3,to:Vec3)->Option<Scalar>{let d=to-from;let mut t0=0.0f64;let mut t1=1.0f64;
  for i in 0..3{let (o,dd,lo,hi)=(from.axis(i),d.axis(i),self.min.axis(i),self.max.axis(i));
   if dd.abs()<1e-12{if o<lo||o>hi{return None;}}
   else{let mut a=(lo-o)/dd;let mut b=(hi-o)/dd;if a>b{std::mem::swap(&mut a,&mut b);}
    t0=t0.max(a);t1=t1.min(b);if t0>t1{return None;}}}Some(t0)}}

pub const MAX_TRI_CLIPPING:usize=16;
/// GIM_TRIANGLE_CONTACT.
#[derive(Clone,Debug,PartialEq)]
pub struct GimTriangleContact{pub penetration_depth:Scalar,
 pub separating_normal:Vec3,pub points:Vec<Vec3>}
impl GimTriangleContact{pub fn new(normal:Vec3,depth:Scalar)->Self{
  Self{penetration_depth:depth,separating_normal:normal.normalized(),
   points:Vec::new()}}
 pub fn add_point(&mut self,p:Vec3){if self.points.len()<MAX_TRI_CLIPPING{
  self.points.push(p);}}
 pub fn point_count(&self)->usize{self.points.len()}}
/// btPrimitiveTriangle: vertices, plane (normal, d via w), margin.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtPrimitiveTriangle{pub vertices:[Vec3;3],pub plane_normal:Vec3,
 pub plane_d:Scalar,pub margin:Scalar}
impl BtPrimitiveTriangle{pub fn new(vertices:[Vec3;3])->Self{
  let mut t=Self{vertices,plane_normal:Vec3::ZERO,plane_d:0.0,margin:0.01};
  t.build_tri_plane();t}
 pub fn build_tri_plane(&mut self){
  self.plane_normal=(self.vertices[1]-self.vertices[0])
   .cross(self.vertices[2]-self.vertices[0]).normalized();
  self.plane_d=-self.plane_normal.dot(self.vertices[0]);}
 pub fn apply_transform(&mut self,origin:Vec3,basis_rows:[Vec3;3]){
  let xf=|p:Vec3|Vec3::new(basis_rows[0].dot(p),basis_rows[1].dot(p),
   basis_rows[2].dot(p))+origin;
  self.vertices=self.vertices.map(xf);self.build_tri_plane();}
 pub fn bound(&self)->Aabb{Aabb::from_points(&self.vertices).expanded(self.margin)}
 pub fn centroid(&self)->Vec3{(self.vertices[0]+self.vertices[1]
  +self.vertices[2])*(1.0/3.0)}
 pub fn area(&self)->Scalar{0.5*(self.vertices[1]-self.vertices[0])
  .cross(self.vertices[2]-self.vertices[0]).length()}
 pub fn distance_to_point(&self,p:Vec3)->Scalar{
  self.plane_normal.dot(p)+self.plane_d}}
/// btTriangleShapeEx: primitive triangle plus collision helpers.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BtTriangleShapeEx{pub triangle:BtPrimitiveTriangle}
impl BtTriangleShapeEx{pub fn new(vertices:[Vec3;3])->Self{
  Self{triangle:BtPrimitiveTriangle::new(vertices)}}
 pub fn bound(&self)->Aabb{self.triangle.bound()}}

/// merge_points: deduplicate points closer than epsilon.
pub fn merge_points(points:&[Vec3],eps:Scalar)->Vec<Vec3>{
 let mut out:Vec<Vec3>=Vec::new();
 for &p in points{if !out.iter().any(|q|(*q-p).length2()<=eps*eps){
  out.push(p);}}out}
/// overlap_test_conservative: AABB + plane-side conservative rejection.
pub fn overlap_test_conservative(a:&BtPrimitiveTriangle,
 b:&BtPrimitiveTriangle)->bool{
 if !a.bound().overlaps(b.bound()){return false;}
 let side=|t:&BtPrimitiveTriangle,o:&BtPrimitiveTriangle|{
  let ds=o.vertices.map(|p|t.distance_to_point(p));
  ds.iter().all(|d|*d>t.margin+o.margin)||ds.iter().all(|d|*d<-(t.margin+o.margin))};
 !side(a,b)&&!side(b,a)}
/// clip_triangle: clip triangle a by the three edge planes of b
/// (projected contact patch approximation).
pub fn clip_triangle(a:&BtPrimitiveTriangle,b:&BtPrimitiveTriangle)->Vec<Vec3>{
 let mut poly=a.vertices.to_vec();
 for i in 0..3{let e0=b.vertices[i];let e1=b.vertices[(i+1)%3];
  let n=(e1-e0).cross(b.plane_normal).normalized();
  // keep side containing b centroid
  let sign=if n.dot(b.centroid()-e0)>=0.0{1.0}else{-1.0};
  let normal=n*sign;let d=-normal.dot(e0);
  let mut next=Vec::new();if poly.is_empty(){break;}
  let mut prev=poly[poly.len()-1];let mut pd=normal.dot(prev)+d;
  for &cur in &poly{let cd=normal.dot(cur)+d;
   if cd>=0.0{if pd<0.0{next.push(prev+(cur-prev)*(pd/(pd-cd)));}next.push(cur);}
   else if pd>=0.0{next.push(prev+(cur-prev)*(pd/(pd-cd)));}
   prev=cur;pd=cd;}
  poly=next;}
 merge_points(&poly,1e-6)}
/// find_triangle_collision_clip_method: contact from clipped patch and
/// plane distances; None when conservatively separated.
pub fn find_triangle_collision_clip_method(a:&BtPrimitiveTriangle,
 b:&BtPrimitiveTriangle)->Option<GimTriangleContact>{
 if !overlap_test_conservative(a,b){return None;}
 let patch=clip_triangle(a,b);
 let depth_a=b.vertices.iter().map(|p|-a.distance_to_point(*p))
  .fold(f64::NEG_INFINITY,f64::max);
 let depth_b=a.vertices.iter().map(|p|-b.distance_to_point(*p))
  .fold(f64::NEG_INFINITY,f64::max);
 let (normal,depth)=if depth_a<=depth_b{(a.plane_normal,depth_a)}
  else{(-b.plane_normal,depth_b)};
 if depth<-(a.margin+b.margin){return None;}
 let mut contact=GimTriangleContact::new(normal,depth.max(0.0));
 for p in patch{contact.add_point(p);}
 if contact.points.is_empty(){contact.add_point(a.centroid());}
 Some(contact)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn overlapping_tris(){let a=BtPrimitiveTriangle::new([Vec3::ZERO,
   Vec3::new(2.0,0.0,0.0),Vec3::new(0.0,2.0,0.0)]);
  let b=BtPrimitiveTriangle::new([Vec3::new(0.5,0.5,-0.1),
   Vec3::new(2.5,0.5,-0.1),Vec3::new(0.5,2.5,-0.1)]);
  assert!(overlap_test_conservative(&a,&b));
  assert!(find_triangle_collision_clip_method(&a,&b).is_some());}}
