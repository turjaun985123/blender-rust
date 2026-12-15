//! Trilinear/MAC interpolation
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/interpol.h` (324 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/interpol.h";
pub const ORIGINAL_LINES: u32 = 324;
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

fn clampi(v:i32,hi:i32)->i32{v.clamp(0,hi.max(0))}
fn idx(size:Vec3i,x:i32,y:i32,z:i32)->usize{((clampi(z,size.z-1)*size.y+clampi(y,size.y-1))*size.x+clampi(x,size.x-1)) as usize}
pub fn check_index_interpol(size:Vec3i,pos:Vec3)->bool{pos.x>=0.0&&pos.y>=0.0&&pos.z>=0.0&&pos.x<=(size.x-1)as Real&&pos.y<=(size.y-1)as Real&&pos.z<=(size.z-1)as Real}

pub fn fd_tangent(p0:Vec3,p1:Vec3,_p2:Vec3)->Vec3{p1-p0}
pub fn cr_tangent(p0:Vec3,_p1:Vec3,p2:Vec3)->Vec3{(p2-p0)*0.5}
pub fn hermite_spline(p0:Vec3,p1:Vec3,m0:Vec3,m1:Vec3,t:Real)->Vec3{let t2=t*t;let t3=t2*t;p0*(2.*t3-3.*t2+1.)+m0*(t3-2.*t2+t)+p1*(-2.*t3+3.*t2)+m1*(t3-t2)}
pub fn interpol(data:&[Real],size:Vec3i,pos:Vec3)->Real{
 let x0=pos.x.floor()as i32;let y0=pos.y.floor()as i32;let z0=pos.z.floor()as i32;
 let fx=pos.x-x0 as Real;let fy=pos.y-y0 as Real;let fz=pos.z-z0 as Real;let mut s=0.0;
 for dz in 0..2{for dy in 0..2{for dx in 0..2{let w=(if dx==0{1.-fx}else{fx})*(if dy==0{1.-fy}else{fy})*(if dz==0{1.-fz}else{fz});s+=w*data[idx(size,x0+dx,y0+dy,z0+dz)];}}}s}
pub fn interpol_vec3(data:&[Vec3],size:Vec3i,pos:Vec3)->Vec3{Vec3::new(interpol(&data.iter().map(|v|v.x).collect::<Vec<_>>(),size,pos),interpol(&data.iter().map(|v|v.y).collect::<Vec<_>>(),size,pos),interpol(&data.iter().map(|v|v.z).collect::<Vec<_>>(),size,pos))}
pub fn interpol_component(data:&[Vec3],size:Vec3i,pos:Vec3,c:usize)->Real{interpol_vec3(data,size,pos).get(c)}
pub fn set_interpol(data:&mut[Real],size:Vec3i,pos:Vec3,val:Real){
 let x0=pos.x.floor()as i32;let y0=pos.y.floor()as i32;let z0=pos.z.floor()as i32;
 let fx=pos.x-x0 as Real;let fy=pos.y-y0 as Real;let fz=pos.z-z0 as Real;
 for dz in 0..2{for dy in 0..2{for dx in 0..2{let w=(if dx==0{1.-fx}else{fx})*(if dy==0{1.-fy}else{fy})*(if dz==0{1.-fz}else{fz});let i=idx(size,x0+dx,y0+dy,z0+dz);data[i]+=w*val;}}}}
pub fn interpol_mac(data:&[Vec3],size:Vec3i,pos:Vec3)->Vec3{
 // MAC components live on staggered faces: shift each component by -0.5 along its axis.
 Vec3::new(interpol_component(data,size,pos-Vec3::new(0.5,0.,0.),0),interpol_component(data,size,pos-Vec3::new(0.,0.5,0.),1),interpol_component(data,size,pos-Vec3::new(0.,0.,0.5),2))}
pub fn set_interpol_mac(data:&mut[Vec3],size:Vec3i,pos:Vec3,val:Vec3){let c=interpol_mac(data,size,pos);let d=val-c;let i=idx(size,pos.x.round()as i32,pos.y.round()as i32,pos.z.round()as i32);if i<data.len(){data[i]=data[i]+d;}}
#[cfg(test)]mod tests{use super::*;#[test]fn lin(){let d=vec![0.,1.,2.,3.,4.,5.,6.,7.];assert!((interpol(&d,Vec3i::new(2,2,2),Vec3::splat(0.5))-3.5).abs()<1e-5);}}
