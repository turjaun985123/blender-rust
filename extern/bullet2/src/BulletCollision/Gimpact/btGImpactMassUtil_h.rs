//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btGImpactMassUtil.h` (Blender upstream 7d892b4e).
//! License: GIMPACT zlib-style license (Francisco Leon Najera, 2007). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btGImpactMassUtil.h";
pub const ORIGINAL_LINES: u32 = 56;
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
 pub fn min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}

/// Diagonal inertia tensor approximation used by GIMPACT mass util.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Inertia{pub ix:Scalar,pub iy:Scalar,pub iz:Scalar}
/// gim_get_point_inertia: inertia of a point mass about the origin.
pub fn gim_get_point_inertia(mass:Scalar,p:Vec3)->Inertia{
 Inertia{ix:mass*(p.y*p.y+p.z*p.z),iy:mass*(p.x*p.x+p.z*p.z),
  iz:mass*(p.x*p.x+p.y*p.y)}}
/// gim_inertia_add_transformed: add inertia of a mass whose local inertia
/// is `local`, translated by `offset` (parallel-axis theorem).
pub fn gim_inertia_add_transformed(acc:Inertia,local:Inertia,mass:Scalar,
 offset:Vec3)->Inertia{let p=gim_get_point_inertia(mass,offset);
 Inertia{ix:acc.ix+local.ix+p.ix,iy:acc.iy+local.iy+p.iy,
  iz:acc.iz+local.iz+p.iz}}
/// Inertia of a solid box about its centre.
pub fn box_inertia(mass:Scalar,half:Vec3)->Inertia{let m=mass/3.0;
 Inertia{ix:m*(half.y*half.y+half.z*half.z),
  iy:m*(half.x*half.x+half.z*half.z),iz:m*(half.x*half.x+half.y*half.y)}}
/// Centre of mass + inertia for a set of point masses.
pub fn points_mass_properties(points:&[(Scalar,Vec3)])->(Scalar,Vec3,Inertia){
 let total:Scalar=points.iter().map(|p|p.0).sum();
 if total<=0.0{return (0.0,Vec3::ZERO,Inertia::default());}
 let com=points.iter().fold(Vec3::ZERO,|a,p|a+p.1*p.0)*(1.0/total);
 let inertia=points.iter().fold(Inertia::default(),|a,p|
  gim_inertia_add_transformed(a,Inertia::default(),p.0,p.1-com));
 (total,com,inertia)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn point_inertia(){let i=gim_get_point_inertia(2.0,Vec3::new(1.0,0.0,0.0));
  assert_eq!(i.ix,0.0);assert_eq!(i.iy,2.0);
  let (m,com,_)=points_mass_properties(&[(1.0,Vec3::ZERO),
   (1.0,Vec3::new(2.0,0.0,0.0))]);assert_eq!(m,2.0);assert_eq!(com.x,1.0);}}
