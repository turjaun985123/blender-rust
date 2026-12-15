//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionShapes/btBoxShape.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btBoxShape.cpp";
pub const ORIGINAL_LINES: u32 = 45;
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

/// btBoxShape core: half extents with margin folded in upstream style
/// (m_implicitShapeDimensions = halfExtents - margin).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BoxShape{pub half_extents:Vec3,pub margin:f32,pub local_scaling:Vec3}
impl BoxShape{
 pub fn new(half_extents:Vec3)->Self{Self{half_extents,margin:0.04,local_scaling:Vec3::splat(1.0)}}
 pub fn implicit_dimensions(&self)->Vec3{
  Vec3::new((self.half_extents.x-self.margin).max(0.0),(self.half_extents.y-self.margin).max(0.0),(self.half_extents.z-self.margin).max(0.0))}
 pub fn set_margin(&mut self,margin:f32){self.margin=margin;}
 pub fn set_local_scaling(&mut self,scaling:Vec3){self.local_scaling=scaling;}
 pub fn scaled_half_extents(&self)->Vec3{Vec3::new(self.half_extents.x*self.local_scaling.x.abs(),self.half_extents.y*self.local_scaling.y.abs(),self.half_extents.z*self.local_scaling.z.abs())}
 /// localGetSupportingVertexWithoutMargin / WithMargin.
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{let h=self.implicit_dimensions();
  Vec3::new(dir.x.signum()*h.x,dir.y.signum()*h.y,dir.z.signum()*h.z)}
 pub fn support(&self,dir:Vec3)->Vec3{self.support_without_margin(dir)+dir.normalized()*self.margin}
 pub fn aabb(&self,transform:Transform)->Aabb{transform.aabb_of(Aabb::from_center_half(Vec3::ZERO,self.scaled_half_extents()))}
 /// calculateLocalInertia: solid box, (m/12)(h^2+d^2) per axis on full sizes.
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let h=self.scaled_half_extents()*2.0;let f=mass/12.0;
  Vec3::new(f*(h.y*h.y+h.z*h.z),f*(h.x*h.x+h.z*h.z),f*(h.x*h.x+h.y*h.y))}
 pub fn volume(&self)->f32{let h=self.scaled_half_extents()*2.0;h.x*h.y*h.z}
 pub fn contains_local_point(&self,p:Vec3)->bool{let h=self.scaled_half_extents();
  p.x.abs()<=h.x&&p.y.abs()<=h.y&&p.z.abs()<=h.z}
 /// The 8 corners, upstream getVertex order (sign bits x,y,z).
 pub fn vertices(&self)->[Vec3;8]{let h=self.scaled_half_extents();let mut out=[Vec3::ZERO;8];
  for i in 0..8{out[i]=Vec3::new(if i&1==0{-h.x}else{h.x},if i&2==0{-h.y}else{h.y},if i&4==0{-h.z}else{h.z});}out}
}

/// The .cpp defines the constructor, setLocalScaling (recomputing implicit
/// dimensions), getAabb and calculateLocalInertia; scaling behaviour here:
pub fn set_local_scaling(shape:&mut BoxShape,scaling:Vec3){
 shape.set_local_scaling(scaling);
 // upstream clamps margin so implicit dimensions stay non-negative
 let h=shape.scaled_half_extents();
 shape.margin=shape.margin.min(h.x.min(h.y).min(h.z));}
pub fn get_aabb(shape:&BoxShape,transform:Transform)->Aabb{shape.aabb(transform)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn scaling_clamps_margin(){let mut b=BoxShape::new(Vec3::splat(1.0));
  set_local_scaling(&mut b,Vec3::splat(0.01));assert!(b.margin<=0.01+1e-9);
  assert!(b.implicit_dimensions().x>=0.0);}}
