//! Cubic interpolation
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/interpolHigh.h` (204 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/interpolHigh.h";
pub const ORIGINAL_LINES: u32 = 204;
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

pub fn cubic_interp(t:Real,p:&[Real;4])->Real{ // Catmull-Rom
 0.5*((2.0*p[1])+(-p[0]+p[2])*t+(2.0*p[0]-5.0*p[1]+4.0*p[2]-p[3])*t*t+(-p[0]+3.0*p[1]-3.0*p[2]+p[3])*t*t*t)}
fn sample(data:&[Real],size:Vec3i,x:i32,y:i32,z:i32)->Real{data[idx(size,x,y,z)]}
pub fn interpol_cubic(data:&[Real],size:Vec3i,pos:Vec3)->Real{
 let x0=pos.x.floor()as i32;let y0=pos.y.floor()as i32;let z0=pos.z.floor()as i32;
 let fx=pos.x-x0 as Real;let fy=pos.y-y0 as Real;let fz=pos.z-z0 as Real;
 let mut zs=[0.0;4];
 for dz in 0..4{let mut ys=[0.0;4];for dy in 0..4{let xs=[sample(data,size,x0-1,y0+dy-1,z0+dz-1),sample(data,size,x0,y0+dy-1,z0+dz-1),sample(data,size,x0+1,y0+dy-1,z0+dz-1),sample(data,size,x0+2,y0+dy-1,z0+dz-1)];ys[dy as usize]=cubic_interp(fx,&xs);}zs[dz as usize]=cubic_interp(fy,&ys);}
 cubic_interp(fz,&zs)}
pub fn interpol_cubic_2d(data:&[Real],size:Vec3i,pos:Vec3)->Real{interpol_cubic(data,Vec3i::new(size.x,size.y,1),Vec3::new(pos.x,pos.y,0.0))}
pub fn interpol_cubic_mac(data:&[Vec3],size:Vec3i,pos:Vec3)->Vec3{
 let comp=|c:usize,shift:Vec3|{let d:Vec<Real>=data.iter().map(|v|v.get(c)).collect();interpol_cubic(&d,size,pos-shift)};
 Vec3::new(comp(0,Vec3::new(0.5,0.,0.)),comp(1,Vec3::new(0.,0.5,0.)),comp(2,Vec3::new(0.,0.,0.5)))}
#[cfg(test)]mod tests{use super::*;#[test]fn cubic(){assert!((cubic_interp(0.0,&[0.,1.,2.,3.])-1.).abs()<1e-6);let d=vec![1.0;27];assert!((interpol_cubic(&d,Vec3i::new(3,3,3),Vec3::splat(1.))-1.).abs()<1e-5);}}
