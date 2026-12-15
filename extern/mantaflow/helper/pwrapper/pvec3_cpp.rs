//! Python Vec3/Vec4 value semantics
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/pwrapper/pvec3.cpp` (416 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/pvec3.cpp";
pub const ORIGINAL_LINES: u32 = 416;
pub const STATUS: &str = "written-partial: CPython PyTypeObject slots, refcounting and PbVecInitialize module registration unported";

pub type Real=f32;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Real,pub y:Real,pub z:Real}
impl Vec3{
 pub fn new(x:Real,y:Real,z:Real)->Self{Self{x,y,z}}
 pub fn splat(v:Real)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->Real{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn norm_square(self)->Real{self.dot(self)}
 pub fn norm(self)->Real{self.norm_square().sqrt()}
 pub fn normalized(self)->Self{let n=self.norm();if n==0.0{Self::default()}else{self*(1.0/n)}}
 pub fn is_valid(self)->bool{self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()}
 pub fn get(&self,i:usize)->Real{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Real> for Vec3{type Output=Self;fn mul(self,s:Real)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Real> for Vec3{type Output=Self;fn div(self,s:Real)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Vec3i{pub x:i32,pub y:i32,pub z:i32}
impl Vec3i{pub fn new(x:i32,y:i32,z:i32)->Self{Self{x,y,z}}}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PbVec3(pub Vec3);
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PbVec4{pub x:Real,pub y:Real,pub z:Real,pub w:Real}
impl PbVec3{
 pub fn new(v:Vec3)->Self{Self(v)}
 pub fn init(args:&[Real])->Result<Self,String>{match args.len(){0=>Ok(Self::default()),1=>Ok(Self(Vec3::splat(args[0]))),3=>Ok(Self(Vec3::new(args[0],args[1],args[2]))),_=>Err("Vec3 takes 0, 1 or 3 arguments".into())}}
 pub fn repr(&self)->String{format!("Vec3({},{},{})",self.0.x,self.0.y,self.0.z)}
 pub fn add(self,o:Self)->Self{Self(self.0+o.0)} pub fn sub(self,o:Self)->Self{Self(self.0-o.0)}
 pub fn mult(self,s:Real)->Self{Self(self.0*s)} pub fn div(self,s:Real)->Self{Self(self.0/s)}
 pub fn negative(self)->Self{Self(-self.0)}
 pub fn cast_py(v:Vec3)->Self{Self(v)} pub fn to_vec3(self)->Vec3{self.0}
}
impl PbVec4{
 pub fn init(args:&[Real])->Result<Self,String>{match args.len(){0=>Ok(Self::default()),1=>Ok(Self{x:args[0],y:args[0],z:args[0],w:args[0]}),4=>Ok(Self{x:args[0],y:args[1],z:args[2],w:args[3]}),_=>Err("Vec4 takes 0, 1 or 4 arguments".into())}}
 pub fn repr(&self)->String{format!("Vec4({},{},{},{})",self.x,self.y,self.z,self.w)}
 pub fn add(self,o:Self)->Self{Self{x:self.x+o.x,y:self.y+o.y,z:self.z+o.z,w:self.w+o.w}}
 pub fn sub(self,o:Self)->Self{Self{x:self.x-o.x,y:self.y-o.y,z:self.z-o.z,w:self.w-o.w}}
 pub fn mult(self,s:Real)->Self{Self{x:self.x*s,y:self.y*s,z:self.z*s,w:self.w*s}}
 pub fn div(self,s:Real)->Self{self.mult(1.0/s)} pub fn negative(self)->Self{self.mult(-1.0)}
}
pub fn pb_vec_initialize()->[&'static str;2]{["Vec3","Vec4"]}
#[cfg(test)]mod tests{use super::*;#[test]fn ops(){let a=PbVec3::init(&[1.,2.,3.]).unwrap();assert_eq!(a.add(a).0,Vec3::new(2.,4.,6.));assert!(PbVec4::init(&[1.,2.]).is_err());assert_eq!(a.repr(),"Vec3(1,2,3)");}}
