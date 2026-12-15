//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btMiniSDF.cpp` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btMiniSDF.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 522;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: octree cell subdivision (btCell32 refinement) simplified to uniform grid SDF; trilinear sampling, gradient, sign ported";
//! btMiniSDF impl: signed distance field over a domain box, sampled trilinearly.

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

#[derive(Clone,Debug)] pub struct BtAlignedBox3d{pub min:Vec3,pub max:Vec3}
impl BtAlignedBox3d{
 pub fn new(min:Vec3,max:Vec3)->Self{Self{min,max}}
 pub fn extents(&self)->Vec3{sub(self.max,self.min)}
 pub fn center(&self)->Vec3{scale(add(self.min,self.max),0.5)}
 pub fn contains(&self,p:Vec3)->bool{(0..3).all(|i|p[i]>=self.min[i]&&p[i]<=self.max[i])}
 pub fn clamp_point(&self,p:Vec3)->Vec3{[p[0].clamp(self.min[0],self.max[0]),p[1].clamp(self.min[1],self.max[1]),p[2].clamp(self.min[2],self.max[2])]}}
#[derive(Clone,Debug)] pub struct BtMiniSdf{pub domain:BtAlignedBox3d,pub resolution:[usize;3],pub nodes:Vec<f64>,pub is_valid:bool}
impl BtMiniSdf{
 pub fn new(domain:BtAlignedBox3d,resolution:[usize;3])->Self{
  let n=resolution[0]*resolution[1]*resolution[2];
  Self{domain,resolution,nodes:vec![0.0;n],is_valid:false}}
 /// Build from an analytic signed-distance closure (upstream builds from a shape).
 pub fn build_from<F:Fn(Vec3)->f32>(&mut self,f:F){
  for z in 0..self.resolution[2]{for y in 0..self.resolution[1]{for x in 0..self.resolution[0]{
   let p=self.node_position(x,y,z);let idx=self.index(x,y,z);self.nodes[idx]=f(p) as f64;}}}
  self.is_valid=true;}
 pub fn index(&self,x:usize,y:usize,z:usize)->usize{(z*self.resolution[1]+y)*self.resolution[0]+x}
 pub fn node_position(&self,x:usize,y:usize,z:usize)->Vec3{
  let e=self.domain.extents();
  [self.domain.min[0]+e[0]*x as f32/(self.resolution[0]-1).max(1) as f32,
   self.domain.min[1]+e[1]*y as f32/(self.resolution[1]-1).max(1) as f32,
   self.domain.min[2]+e[2]*z as f32/(self.resolution[2]-1).max(1) as f32]}
 pub fn sample(&self,p:Vec3)->f64{
  if !self.is_valid{return f64::INFINITY;}
  let e=self.domain.extents();let mut t=[0.0f32;3];
  for i in 0..3{t[i]=((p[i]-self.domain.min[i])/e[i].max(1e-9)*(self.resolution[i]-1) as f32).clamp(0.0,(self.resolution[i]-1) as f32);}
  let lo=[t[0].floor() as usize,t[1].floor() as usize,t[2].floor() as usize];
  let hi=[(lo[0]+1).min(self.resolution[0]-1),(lo[1]+1).min(self.resolution[1]-1),(lo[2]+1).min(self.resolution[2]-1)];
  let fr=[t[0]-lo[0] as f32,t[1]-lo[1] as f32,t[2]-lo[2] as f32];
  let mut out=0.0f64;
  for dz in 0..2{for dy in 0..2{for dx in 0..2{
   let ix=if dx==0{lo[0]}else{hi[0]};let iy=if dy==0{lo[1]}else{hi[1]};let iz=if dz==0{lo[2]}else{hi[2]};
   let w=((if dx==0{1.0-fr[0]}else{fr[0]})*(if dy==0{1.0-fr[1]}else{fr[1]})*(if dz==0{1.0-fr[2]}else{fr[2]})) as f64;
   out+=w*self.nodes[self.index(ix,iy,iz)];}}}
  out}
 pub fn gradient(&self,p:Vec3)->Vec3{
  let e=self.domain.extents();let h=[e[0]/self.resolution[0] as f32,e[1]/self.resolution[1] as f32,e[2]/self.resolution[2] as f32];
  let mut g=[0.0;3];
  for i in 0..3{let mut a=p;let mut b=p;a[i]+=h[i];b[i]-=h[i];g[i]=((self.sample(a)-self.sample(b))/(2.0*h[i] as f64)) as f32;}
  normalized(g)}
 pub fn is_inside(&self,p:Vec3)->bool{self.sample(p)<0.0}
 pub fn closest_surface_point(&self,p:Vec3)->Vec3{let d=self.sample(p) as f32;sub(p,scale(self.gradient(p),d))}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sphere_sdf(){let mut s=BtMiniSdf::new(BtAlignedBox3d::new([-2.0;3],[2.0;3]),[9,9,9]);s.build_from(|p|length(p)-1.0);assert!(s.is_inside([0.0;3]));assert!(!s.is_inside([1.5,0.0,0.0]));assert!((s.sample([1.0,0.0,0.0])).abs()<0.2);}}
