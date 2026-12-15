//! Vector3D isValid/toString specializations
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/vectorbase.cpp` (49 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/vectorbase.cpp";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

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

impl Vec3{
 pub fn vmin(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn vmax(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn sum(self)->Real{self.x+self.y+self.z}
 pub fn abs(self)->Self{Self::new(self.x.abs(),self.y.abs(),self.z.abs())}
 pub fn to_string(&self)->String{format!("({},{},{})",self.x,self.y,self.z)}
}
impl std::ops::Mul for Vec3{type Output=Self;fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}}
impl std::ops::Div for Vec3{type Output=Self;fn div(self,o:Self)->Self{Self::new(self.x/o.x,self.y/o.y,self.z/o.z)}}
pub fn not_zero(v:Vec3)->bool{v.x!=0.0||v.y!=0.0||v.z!=0.0}
pub fn vmin(a:Vec3,b:Vec3)->Vec3{a.vmin(b)} pub fn vmax(a:Vec3,b:Vec3)->Vec3{a.vmax(b)}
pub fn dot(a:Vec3,b:Vec3)->Real{a.dot(b)} pub fn cross(a:Vec3,b:Vec3)->Vec3{a.cross(b)}
pub fn project_normal_to(v:Vec3,n:Vec3)->Vec3{let nn=n.normalized();v-nn*v.dot(nn)}
pub fn norm(v:Vec3)->Real{v.norm()} pub fn norm_square(v:Vec3)->Real{v.norm_square()}
pub fn sum(v:Vec3)->Real{v.sum()} pub fn abs(v:Vec3)->Vec3{v.abs()}
pub fn get_normalized(v:Vec3)->Vec3{v.normalized()}
pub fn normalize(v:&mut Vec3)->Real{let n=v.norm();if n!=0.0{*v=*v*(1.0/n);}n}
pub fn get_orthogonal_vector(v:Vec3)->Vec3{let a=if v.x.abs()<0.9{Vec3::new(1.,0.,0.)}else{Vec3::new(0.,1.,0.)};v.cross(a).normalized()}
pub fn vec_to_angle(v:Vec3)->(Real,Real){let n=v.normalized();(n.y.atan2(n.x),n.z.clamp(-1.,1.).acos())}
pub fn reflect_vector(t:Vec3,n:Vec3)->Vec3{let nn=n.normalized();t-nn*(2.0*t.dot(nn))}
pub fn refract_vector(t:Vec3,n:Vec3,eta:Real)->Vec3{let nn=n.normalized();let cosi=-t.normalized().dot(nn);let k=1.0-eta*eta*(1.0-cosi*cosi);if k<0.0{reflect_vector(t,n)}else{t.normalized()*eta+nn*(eta*cosi-k.sqrt())}}
pub fn to_vec3(v:Real)->Vec3{Vec3::splat(v)}
pub fn to_vec3i(v:Vec3)->Vec3i{Vec3i::new(v.x as i32,v.y as i32,v.z as i32)}
pub fn to_vec3i_round(v:Vec3)->Vec3i{Vec3i::new(v.x.round()as i32,v.y.round()as i32,v.z.round()as i32)}
pub fn to_vec3i_floor(v:Vec3)->Vec3i{Vec3i::new(v.x.floor()as i32,v.y.floor()as i32,v.z.floor()as i32)}
pub fn to_vec3i_checked(v:Vec3)->Vec3i{to_vec3i_floor(v)}
pub fn to_vec3d(v:Vec3)->[f64;3]{[v.x as f64,v.y as f64,v.z as f64]}
pub fn to_vec3f(v:[f64;3])->Vec3{Vec3::new(v[0]as Real,v[1]as Real,v[2]as Real)}
pub fn clamp_vec3(a:Vec3,b:Vec3,c:Vec3)->Vec3{Vec3::new(a.x.clamp(b.x,c.x),a.y.clamp(b.y,c.y),a.z.clamp(b.z,c.z))}
pub fn safe_divide_vec3(a:Vec3,b:Vec3)->Vec3{let d=|x:Real,y:Real|if y==0.0{0.0}else{x/y};Vec3::new(d(a.x,b.x),d(a.y,b.y),d(a.z,b.z))}
pub fn nmod_vec3(a:Vec3,b:Vec3)->Vec3{let m=|x:Real,y:Real|if y==0.0{x}else{x-y*(x/y).floor()};Vec3::new(m(a.x,b.x),m(a.y,b.y),m(a.z,b.z))}

pub fn is_valid(v:Vec3)->bool{v.is_valid()}
pub fn to_string(v:&Vec3)->String{v.to_string()}
pub fn to_string_i(v:&Vec3i)->String{format!("({},{},{})",v.x,v.y,v.z)}
#[cfg(test)]mod tests{use super::*;#[test]fn s(){assert!(is_valid(Vec3::splat(0.)));assert_eq!(to_string(&Vec3::new(1.,2.,3.)),"(1,2,3)");}}
