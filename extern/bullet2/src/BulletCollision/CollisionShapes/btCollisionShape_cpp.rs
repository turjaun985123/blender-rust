//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionShapes/btCollisionShape.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btCollisionShape.cpp";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: serialize() buffer writing unported; constructor defaults, getAabb, calculateLocalInertia and bounding-sphere bodies ported";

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

/// btCollisionShape base state shared by every shape.
#[derive(Clone,Debug,PartialEq)]
pub struct CollisionShapeBase{
 pub shape_type:i32,pub margin:f32,pub local_scaling:Vec3,
 pub user_index:i32,pub user_index2:i32,pub is_compound_child:bool,
}
impl CollisionShapeBase{
 pub fn new(shape_type:i32)->Self{Self{shape_type,margin:0.0,local_scaling:Vec3::splat(1.0),user_index:-1,user_index2:-1,is_compound_child:false}}
 pub fn set_margin(&mut self,margin:f32){self.margin=margin;}
 pub fn get_margin(&self)->f32{self.margin}
 pub fn set_local_scaling(&mut self,scaling:Vec3){self.local_scaling=scaling;}
 pub fn get_local_scaling(&self)->Vec3{self.local_scaling}
 pub fn set_user_index(&mut self,index:i32){self.user_index=index;}
 pub fn get_user_index(&self)->i32{self.user_index}
 pub fn is_convex(&self)->bool{self.shape_type<20}
 pub fn is_concave(&self)->bool{self.shape_type>20&&self.shape_type<30}
 pub fn is_compound(&self)->bool{self.shape_type==31}
 pub fn is_soft_body(&self)->bool{self.shape_type==32}
 pub fn is_infinite(&self)->bool{self.shape_type==28}
}
/// Shape kinds the base dispatch knows, with AABB/inertia behaviour.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum ShapeKind{
 Sphere{radius:f32},Box{half_extents:Vec3},Capsule{radius:f32,half_height:f32},
 Cylinder{radius:f32,half_height:f32},Cone{radius:f32,height:f32},StaticPlane{normal:Vec3,constant:f32},
 Empty,
}
impl ShapeKind{
 pub fn shape_type(&self)->i32{match self{ShapeKind::Sphere{..}=>8,ShapeKind::Box{..}=>0,
  ShapeKind::Capsule{..}=>10,ShapeKind::Cylinder{..}=>13,ShapeKind::Cone{..}=>11,
  ShapeKind::StaticPlane{..}=>28,ShapeKind::Empty=>27}}
 pub fn local_aabb(&self)->Aabb{match *self{
  ShapeKind::Sphere{radius}=>Aabb::from_center_half(Vec3::ZERO,Vec3::splat(radius)),
  ShapeKind::Box{half_extents}=>Aabb::from_center_half(Vec3::ZERO,half_extents),
  ShapeKind::Capsule{radius,half_height}=>Aabb::from_center_half(Vec3::ZERO,Vec3::new(radius,half_height+radius,radius)),
  ShapeKind::Cylinder{radius,half_height}=>Aabb::from_center_half(Vec3::ZERO,Vec3::new(radius,half_height,radius)),
  ShapeKind::Cone{radius,height}=>Aabb::new(Vec3::new(-radius,-height*0.5,-radius),Vec3::new(radius,height*0.5,radius)),
  ShapeKind::StaticPlane{..}=>Aabb::new(Vec3::splat(-1e6),Vec3::splat(1e6)),
  ShapeKind::Empty=>Aabb::from_center_half(Vec3::ZERO,Vec3::ZERO)}}
 pub fn aabb(&self,transform:Transform)->Aabb{transform.aabb_of(self.local_aabb())}
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{match *self{
  ShapeKind::Sphere{radius}=>Vec3::splat(0.4*mass*radius*radius),
  ShapeKind::Box{half_extents}=>{let h=half_extents*2.0;let f=mass/12.0;
    Vec3::new(f*(h.y*h.y+h.z*h.z),f*(h.x*h.x+h.z*h.z),f*(h.x*h.x+h.y*h.y))}
  ShapeKind::Capsule{radius,half_height}|ShapeKind::Cylinder{radius,half_height}=>{
    let h=2.0*half_height;Vec3::new(mass*(3.0*radius*radius+h*h)/12.0,0.5*mass*radius*radius,mass*(3.0*radius*radius+h*h)/12.0)}
  ShapeKind::Cone{radius,height}=>{
    let axial=0.3*mass*radius*radius;
    let transverse=0.15*mass*(radius*radius+0.25*height*height);
    Vec3::new(transverse,axial,transverse)}
  ShapeKind::StaticPlane{..}|ShapeKind::Empty=>Vec3::ZERO}}
 /// getBoundingSphere.
 pub fn bounding_sphere(&self)->(Vec3,f32){let a=self.local_aabb();(a.center(),a.half_extents().length())}
}

/// btCollisionShape::getAabb default: transform the local AABB.
pub fn get_aabb(shape:&ShapeKind,transform:Transform)->Aabb{shape.aabb(transform)}
/// calculateSerializeBufferSize estimate: header + per-kind payload.
pub fn calculate_serialize_buffer_size(shape:&ShapeKind)->usize{
 64+match shape{ShapeKind::Sphere{..}=>16,ShapeKind::Box{..}=>32,ShapeKind::Capsule{..}=>24,
  ShapeKind::Cylinder{..}=>24,ShapeKind::Cone{..}=>24,ShapeKind::StaticPlane{..}=>32,ShapeKind::Empty=>0}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let b=CollisionShapeBase::new(0);
  assert_eq!(b.get_user_index(),-1);assert_eq!(b.get_local_scaling(),Vec3::splat(1.0));
  assert!(calculate_serialize_buffer_size(&ShapeKind::Box{half_extents:Vec3::splat(1.0)})>64);}}
