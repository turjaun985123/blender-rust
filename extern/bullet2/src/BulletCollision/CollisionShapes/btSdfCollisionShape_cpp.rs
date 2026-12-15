//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btSdfCollisionShape.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btSdfCollisionShape.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btSdfCollisionShape impl: concave shape backed by a signed distance field.

pub type Vec3=[f32;3];
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalized(a:Vec3)->Vec3{let l=length(a);if l>1e-12{scale(a,1.0/l)}else{[0.0;3]}}
pub fn mul_comp(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn aabb_of(points:&[Vec3])->(Vec3,Vec3){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for p in points{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}if points.is_empty(){([0.0;3],[0.0;3])}else{(lo,hi)}}
pub fn support_of(points:&[Vec3],dir:Vec3)->Vec3{let mut best=[0.0;3];let mut bd=f32::NEG_INFINITY;for p in points{let d=dot(*p,dir);if d>bd{bd=d;best=*p;}}best}

#[derive(Clone,Debug)] pub struct BtSdfCollisionShape{
 pub domain_min:Vec3,pub domain_max:Vec3,pub resolution:[usize;3],pub distances:Vec<f32>,pub local_scaling:Vec3}
impl BtSdfCollisionShape{
 pub fn new(domain_min:Vec3,domain_max:Vec3,resolution:[usize;3],distances:Vec<f32>)->Self{
  Self{domain_min,domain_max,resolution,distances,local_scaling:[1.0;3]}}
 pub fn from_closure<F:Fn(Vec3)->f32>(domain_min:Vec3,domain_max:Vec3,resolution:[usize;3],f:F)->Self{
  let mut s=Self::new(domain_min,domain_max,resolution,Vec::new());
  let mut d=Vec::with_capacity(resolution[0]*resolution[1]*resolution[2]);
  for z in 0..resolution[2]{for y in 0..resolution[1]{for x in 0..resolution[0]{
   d.push(f(s.node_position(x,y,z)));}}}
  s.distances=d;s}
 pub fn node_position(&self,x:usize,y:usize,z:usize)->Vec3{
  let e=sub(self.domain_max,self.domain_min);
  [self.domain_min[0]+e[0]*x as f32/(self.resolution[0]-1).max(1) as f32,
   self.domain_min[1]+e[1]*y as f32/(self.resolution[1]-1).max(1) as f32,
   self.domain_min[2]+e[2]*z as f32/(self.resolution[2]-1).max(1) as f32]}
 fn index(&self,x:usize,y:usize,z:usize)->usize{(z*self.resolution[1]+y)*self.resolution[0]+x}
 pub fn distance(&self,p:Vec3)->f32{
  // Trilinear sample, clamped to domain.
  let e=sub(self.domain_max,self.domain_min);let mut t=[0.0;3];
  for i in 0..3{t[i]=((p[i]-self.domain_min[i])/e[i].max(1e-9)*(self.resolution[i]-1) as f32).clamp(0.0,(self.resolution[i]-1) as f32);}
  let lo=[t[0].floor() as usize,t[1].floor() as usize,t[2].floor() as usize];
  let hi=[(lo[0]+1).min(self.resolution[0]-1),(lo[1]+1).min(self.resolution[1]-1),(lo[2]+1).min(self.resolution[2]-1)];
  let fr=[t[0]-lo[0] as f32,t[1]-lo[1] as f32,t[2]-lo[2] as f32];
  let mut out=0.0;
  for dz in 0..2{for dy in 0..2{for dx in 0..2{
   let ix=if dx==0{lo[0]}else{hi[0]};let iy=if dy==0{lo[1]}else{hi[1]};let iz=if dz==0{lo[2]}else{hi[2]};
   let w=(if dx==0{1.0-fr[0]}else{fr[0]})*(if dy==0{1.0-fr[1]}else{fr[1]})*(if dz==0{1.0-fr[2]}else{fr[2]});
   out+=w*self.distances.get(self.index(ix,iy,iz)).copied().unwrap_or(f32::INFINITY);}}}out}
 pub fn normal(&self,p:Vec3)->Vec3{
  let e=sub(self.domain_max,self.domain_min);
  let mut g=[0.0;3];
  for i in 0..3{let h=e[i]/self.resolution[i] as f32;let mut a=p;let mut b=p;a[i]+=h;b[i]-=h;g[i]=(self.distance(a)-self.distance(b))/(2.0*h);}
  normalized(g)}
 pub fn local_aabb(&self)->(Vec3,Vec3){(mul_comp(self.domain_min,self.local_scaling),mul_comp(self.domain_max,self.local_scaling))}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 pub fn calculate_local_inertia(&self,_m:f32)->Vec3{[0.0;3]}
 pub fn name(&self)->&'static str{"SDF"}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sdf(){let s=BtSdfCollisionShape::from_closure([-2.0;3],[2.0;3],[9,9,9],|p|length(p)-1.0);assert!(s.distance([0.0;3])<0.0);}}
