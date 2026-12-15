//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btConeShape.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btConeShape.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 173;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! Cone (btConeShape / X / Z variants): apex at +axis*height/2, base disc at -axis*height/2.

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

#[derive(Clone,Debug)] pub struct BtConeShape{pub radius:f32,pub height:f32,pub up_index:usize,pub margin:f32,pub local_scaling:Vec3}
impl BtConeShape{
 pub fn new(radius:f32,height:f32)->Self{Self{radius:radius.abs(),height:height.abs(),up_index:1,margin:0.04,local_scaling:[1.0;3]}}
 pub fn new_x(radius:f32,height:f32)->Self{let mut s=Self::new(radius,height);s.up_index=0;s}
 pub fn new_z(radius:f32,height:f32)->Self{let mut s=Self::new(radius,height);s.up_index=2;s}
 pub fn name(&self)->&'static str{match self.up_index{0=>"ConeX",2=>"ConeZ",_=>"Cone"}}
 pub fn set_radius(&mut self,r:f32){self.radius=r.abs();}
 pub fn set_height(&mut self,h:f32){self.height=h.abs();}
 pub fn set_cone_up_index(&mut self,i:usize){self.up_index=i.min(2);}
 fn axes(&self)->(usize,usize,usize){let u=self.up_index;((u+1)%3,(u+2)%3,u)}
 pub fn sin_angle(&self)->f32{let hyp=(self.radius*self.radius+self.height*self.height).sqrt();if hyp>0.0{self.radius/hyp}else{0.0}}
 /// Support without margin: compare apex vs best point on base rim.
 pub fn support_without_margin(&self,dir:Vec3)->Vec3{
  let (a,b,u)=self.axes();let half=self.height*0.5;
  let mut apex=[0.0;3];apex[u]=half;
  let radial=(dir[a]*dir[a]+dir[b]*dir[b]).sqrt();
  let mut rim=[0.0;3];rim[u]=-half;
  if radial>1e-9{rim[a]=self.radius*dir[a]/radial;rim[b]=self.radius*dir[b]/radial;}
  // Bullet folds margin into dimensions; here exact geometry, margin added by caller path.
  if dot(apex,dir)>=dot(rim,dir){apex}else{rim}}
 pub fn support(&self,dir:Vec3)->Vec3{let p=self.support_without_margin(dir);add(p,scale(normalized(dir),self.margin))}
 pub fn batched_support(&self,dirs:&[Vec3])->Vec<Vec3>{dirs.iter().map(|d|self.support_without_margin(*d)).collect()}
 pub fn local_aabb(&self)->(Vec3,Vec3){let mut lo=[-self.radius;3];let mut hi=[self.radius;3];lo[self.up_index]=-self.height*0.5;hi[self.up_index]=self.height*0.5;(mul_comp(lo,self.local_scaling),mul_comp(hi,self.local_scaling))}
 pub fn set_local_scaling(&mut self,s:Vec3){self.local_scaling=s;}
 /// Solid cone inertia about centroidal axes (approx. as in Bullet box-form fallback refined):
 /// axial (3/10)mr^2, transverse (3/20)m(r^2+h^2/4) shifted to geometric centre.
 pub fn calculate_local_inertia(&self,mass:f32)->Vec3{
  let axial=0.3*mass*self.radius*self.radius;
  let trans=0.15*mass*(self.radius*self.radius+0.25*self.height*self.height)+mass*(self.height*0.25).powi(2);
  let mut out=[trans;3];out[self.up_index]=axial;out}
 pub fn anisotropic_rolling_friction_direction(&self)->Vec3{let mut v=[0.0;3];v[self.up_index]=1.0;v}
 pub fn volume(&self)->f32{std::f32::consts::PI*self.radius*self.radius*self.height/3.0}
}
#[derive(Clone,Debug)] pub struct BtConeShapeData{pub radius:f32,pub height:f32,pub up_index:i32}
impl BtConeShape{pub fn serialize_data(&self)->BtConeShapeData{BtConeShapeData{radius:self.radius,height:self.height,up_index:self.up_index as i32}}}
#[cfg(test)] mod tests{use super::*;#[test] fn apex_and_rim(){let c=BtConeShape::new(1.0,2.0);assert_eq!(c.support_without_margin([0.0,1.0,0.0]),[0.0,1.0,0.0]);assert_eq!(c.support_without_margin([1.0,0.0,0.0]),[1.0,-1.0,0.0]);}}
