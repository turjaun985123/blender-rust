//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionShapes/btCapsuleShape.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btCapsuleShape.cpp";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->f32{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:f32)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Aabb{pub min:Vec3,pub max:Vec3}
impl Aabb{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min:min.min(max),max:min.max(max)}}
 pub fn from_center_half(c:Vec3,h:Vec3)->Self{Self::new(c-h,c+h)}
 pub fn center(self)->Vec3{(self.min+self.max)*0.5}
 pub fn half_extents(self)->Vec3{(self.max-self.min)*0.5}
 pub fn overlaps(self,o:Self)->bool{self.min.x<=o.max.x&&self.max.x>=o.min.x&&self.min.y<=o.max.y&&self.max.y>=o.min.y&&self.min.z<=o.max.z&&self.max.z>=o.min.z}
 pub fn contains_point(self,p:Vec3)->bool{p.x>=self.min.x&&p.x<=self.max.x&&p.y>=self.min.y&&p.y<=self.max.y&&p.z>=self.min.z&&p.z<=self.max.z}
 pub fn expanded(self,m:f32)->Self{Self::new(self.min-Vec3::splat(m),self.max+Vec3::splat(m))}
 pub fn union(self,o:Self)->Self{Self::new(self.min.min(o.min),self.max.max(o.max))}
 /// Slab ray test; returns (t_enter,t_exit) in units of `dir`.
 pub fn ray_interval(self,origin:Vec3,dir:Vec3)->Option<(f32,f32)>{
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::INFINITY);
  for i in 0..3{let (o,d,a,b)=(origin.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
   if d.abs()<1e-12{if o<a||o>b{return None;}}
   else{let (mut t0,mut t1)=((a-o)/d,(b-o)/d);if t0>t1{std::mem::swap(&mut t0,&mut t1);}lo=lo.max(t0);hi=hi.min(t1);if lo>hi{return None;}}}
  Some((lo,hi))}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Quat{
 pub const IDENTITY:Self=Self{x:0.0,y:0.0,z:0.0,w:1.0};
 pub fn from_axis_angle(axis:Vec3,angle:f32)->Self{let a=axis.normalized();let s=(angle*0.5).sin();Self{x:a.x*s,y:a.y*s,z:a.z*s,w:(angle*0.5).cos()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn normalized(self)->Self{let l=(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt();if l>1e-12{Self{x:self.x/l,y:self.y/l,z:self.z/l,w:self.w/l}}else{Self::IDENTITY}}
 pub fn rotate(self,v:Vec3)->Vec3{let q=Vec3::new(self.x,self.y,self.z);v+q.cross(q.cross(v)+v*self.w)*2.0}
 pub fn mul(self,o:Self)->Self{Self{x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}.normalized()}
 /// Row-major rotation matrix columns are images of basis axes.
 pub fn basis(self)->[Vec3;3]{[self.rotate(Vec3::new(1.0,0.0,0.0)),self.rotate(Vec3::new(0.0,1.0,0.0)),self.rotate(Vec3::new(0.0,0.0,1.0))]}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{
 pub const IDENTITY:Self=Self{origin:Vec3::ZERO,rotation:Quat::IDENTITY};
 pub fn new(origin:Vec3,rotation:Quat)->Self{Self{origin,rotation:rotation.normalized()}}
 pub fn apply(self,p:Vec3)->Vec3{self.origin+self.rotation.rotate(p)}
 pub fn apply_dir(self,d:Vec3)->Vec3{self.rotation.rotate(d)}
 pub fn inverse(self)->Self{let r=self.rotation.conjugate();Self{origin:r.rotate(-self.origin),rotation:r}}
 pub fn compose(self,o:Self)->Self{Self{origin:self.apply(o.origin),rotation:self.rotation.mul(o.rotation)}}
 pub fn aabb_of(self,local:Aabb)->Aabb{let c=self.apply(local.center());let h=local.half_extents();let b=self.rotation.basis();
  let e=Vec3::new(b[0].x.abs()*h.x+b[1].x.abs()*h.y+b[2].x.abs()*h.z,b[0].y.abs()*h.x+b[1].y.abs()*h.y+b[2].y.abs()*h.z,b[0].z.abs()*h.x+b[1].z.abs()*h.y+b[2].z.abs()*h.z);
  Aabb::from_center_half(c,e)}
}

/// btCapsuleShape: cylinder segment along `axis` (1 = Y default, 0 = X,
/// 2 = Z for the X/Z variants) capped by hemispheres of `radius`.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CapsuleShape{pub radius:f32,pub half_height:f32,pub axis:usize,pub margin:f32,pub local_scaling:Vec3}
impl CapsuleShape{
 pub fn new(radius:f32,height:f32)->Self{Self{radius,half_height:height*0.5,axis:1,margin:0.04,local_scaling:Vec3::splat(1.0)}}
 pub fn new_x(radius:f32,height:f32)->Self{Self{axis:0,..Self::new(radius,height)}}
 pub fn new_z(radius:f32,height:f32)->Self{Self{axis:2,..Self::new(radius,height)}}
 pub fn segment_endpoints(&self)->(Vec3,Vec3){
  let mut a=Vec3::ZERO;a=a.with_axis(self.axis,-self.half_height);
  let mut b=Vec3::ZERO;b=b.with_axis(self.axis,self.half_height);(a,b)}
 /// localGetSupportingVertex: segment end in dir plus radius along dir.
 pub fn support(&self,dir:Vec3)->Vec3{
  let d=dir.normalized();
  let mut seg=Vec3::ZERO;
  seg=seg.with_axis(self.axis,if d.axis(self.axis)>=0.0{self.half_height}else{-self.half_height});
  seg+d*self.radius}
 pub fn aabb(&self,transform:Transform)->Aabb{
  let mut half=Vec3::splat(self.radius);
  half=half.with_axis(self.axis,self.half_height+self.radius);
  transform.aabb_of(Aabb::from_center_half(Vec3::ZERO,half))}
 /// calculateLocalInertia: upstream approximates with the cylinder formula
 /// over the full height including caps.
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let r=self.radius;let h=2.0*(self.half_height+r);
  let axial=0.5*mass*r*r;
  let transverse=mass*(3.0*r*r+h*h)/12.0;
  let mut out=Vec3::splat(transverse);out=out.with_axis(self.axis,axial);out}
 pub fn volume(&self)->f32{
  let r=self.radius;std::f32::consts::PI*r*r*(2.0*self.half_height)+4.0/3.0*std::f32::consts::PI*r*r*r}
 /// Distance from a point to the capsule surface (negative inside).
 pub fn signed_distance(&self,point:Vec3)->f32{
  let (a,b)=self.segment_endpoints();let ab=b-a;
  let t=((point-a).dot(ab)/ab.length2().max(1e-12)).clamp(0.0,1.0);
  (point-(a+ab*t)).length()-self.radius}
}

/// setLocalScaling: upstream scales radius by the perpendicular axes and
/// half height by the capsule axis.
pub fn set_local_scaling(shape:&mut CapsuleShape,scaling:Vec3){
 shape.local_scaling=scaling;
 let perp=(0..3).filter(|&i|i!=shape.axis).map(|i|scaling.axis(i).abs()).fold(0.0f32,f32::max);
 shape.radius*=perp.max(1e-9);
 shape.half_height*=scaling.axis(shape.axis).abs();}
/// getAabb / calculateLocalInertia forwards.
pub fn get_aabb(shape:&CapsuleShape,transform:Transform)->Aabb{shape.aabb(transform)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn scaling(){let mut c=CapsuleShape::new(1.0,2.0);
  set_local_scaling(&mut c,Vec3::new(2.0,3.0,2.0));
  assert_eq!(c.radius,2.0);assert_eq!(c.half_height,3.0);}}
