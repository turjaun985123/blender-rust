//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btTriangleShapeEx.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btTriangleShapeEx.h";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: btConvexShape GJK support-function interface not ported; primitive triangle + contact types ported";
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

#[cfg(test)]mod tests{use super::*;
 #[test]fn tri_plane(){let t=BtPrimitiveTriangle::new([Vec3::ZERO,
   Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)]);
  assert!((t.plane_normal.z-1.0).abs()<1e-9);assert!((t.area()-0.5).abs()<1e-9);}}
