//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btPolyhedralContactClipping.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btPolyhedralContactClipping.h";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";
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
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:Scalar,pub y:Scalar,pub z:Scalar,pub w:Scalar}
impl Quat{pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar,w:Scalar)->Self{Self{x,y,z,w}}
 pub fn axis_angle(axis:Vec3,angle:Scalar)->Self{let a=axis.normalized();let s=(angle*0.5).sin();
  Self::new(a.x*s,a.y*s,a.z*s,(angle*0.5).cos())}
 pub fn conjugate(self)->Self{Self::new(-self.x,-self.y,-self.z,self.w)}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();
  if l>1e-12{Self::new(self.x/l,self.y/l,self.z/l,self.w/l)}else{Self::IDENTITY}}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);
  v+q.cross(q.cross(v)+v*self.w)*2.0}
 pub fn angle(self)->Scalar{2.0*clamp(self.normalized().w.abs(),-1.0,1.0).acos()}
 pub fn axis(self)->Vec3{let q=self.normalized();let s=(1.0-q.w*q.w).max(0.0).sqrt();
  if s<1e-9{Vec3::new(1.0,0.0,0.0)}else{Vec3::new(q.x/s,q.y/s,q.z/s)}}}
impl std::ops::Mul for Quat{type Output=Self;fn mul(self,o:Self)->Self{Self::new(
 self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
 self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
 self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
 self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z).normalized()}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation}}
 pub fn apply(self,p:Vec3)->Vec3{self.origin+self.rotation.rotate(p)}
 pub fn apply_dir(self,d:Vec3)->Vec3{self.rotation.rotate(d)}
 pub fn inverse(self)->Self{let r=self.rotation.conjugate();
  Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn inverse_apply(self,p:Vec3)->Vec3{self.rotation.conjugate().rotate(p-self.origin)}}

/// Vertex list type (btVertexArray).
pub type VertexArray=Vec<Vec3>;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct HullFace{pub plane:[Scalar;4],pub indices:Vec<usize>,pub connected_faces:Vec<i32>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ConvexPolyhedron{pub vertices:Vec<Vec3>,pub faces:Vec<HullFace>,pub edges:Vec<(usize,usize)>}
/// Declaration surface of btPolyhedralContactClipping: the four static
/// entry points, as a trait so hull representations can vary. The
/// implementation lives in the companion _cpp module.
pub trait PolyhedralContactClipping{
 fn clip_hull_against_hull(separating_normal:Vec3,a:&ConvexPolyhedron,b:&ConvexPolyhedron,
  ta:&Transform,tb:&Transform)->Vec<(Vec3,Scalar)>;
 fn clip_face_against_hull(separating_normal:Vec3,a:&ConvexPolyhedron,ta:&Transform,
  verts_b:&[Vec3])->Vec<(Vec3,Scalar)>;
 fn find_separating_axis(a:&ConvexPolyhedron,b:&ConvexPolyhedron,ta:&Transform,tb:&Transform)
  ->Option<(Vec3,Scalar)>;
 fn clip_face(input:&[Vec3],plane_normal:Vec3,plane_eq:Scalar)->VertexArray;}
/// Reference Sutherland-Hodgman implementation of clip_face, provided in
/// the header as upstream inlines small helpers there.
pub fn clip_face(input:&[Vec3],plane_normal:Vec3,plane_eq:Scalar)->VertexArray{
 let mut out=Vec::new();if input.is_empty(){return out;}
 let mut prev=input[input.len()-1];let mut dp=plane_normal.dot(prev)+plane_eq;
 for &cur in input{let dc=plane_normal.dot(cur)+plane_eq;
  if dc<=0.0{if dp>0.0{out.push(prev+(cur-prev)*(dp/(dp-dc)));}out.push(cur);}
  else if dp<=0.0{out.push(prev+(cur-prev)*(dp/(dp-dc)));}
  prev=cur;dp=dc;}
 out}
#[cfg(test)]mod tests{use super::*;
 #[test]fn clip_half(){let p=vec![Vec3::new(-2.0,0.0,0.0),Vec3::new(2.0,0.0,0.0),
   Vec3::new(2.0,2.0,0.0),Vec3::new(-2.0,2.0,0.0)];
  for v in clip_face(&p,Vec3::new(1.0,0.0,0.0),0.0){assert!(v.x<=1e-9);}}}
