//! Common grid kernels
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/preprocessed/commonkernels.h` (1300 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/commonkernels.h";
pub const ORIGINAL_LINES: u32 = 1300;
pub const STATUS: &str = "written-partial: preprocessor KernelBase/OpenMP scaffolding and mex conversion kernels unported; grid operators ported";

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

#[derive(Clone,Debug)]
pub struct Grid<T:Clone>{pub size:Vec3i,pub data:Vec<T>}
impl<T:Clone>Grid<T>{
 pub fn new(size:Vec3i,init:T)->Self{Self{size,data:vec![init;(size.x.max(0)*size.y.max(0)*size.z.max(0))as usize]}}
 pub fn index(&self,x:i32,y:i32,z:i32)->usize{let cx=x.clamp(0,(self.size.x-1).max(0));let cy=y.clamp(0,(self.size.y-1).max(0));let cz=z.clamp(0,(self.size.z-1).max(0));((cz*self.size.y+cy)*self.size.x+cx)as usize}
 pub fn get(&self,x:i32,y:i32,z:i32)->&T{&self.data[self.index(x,y,z)]}
 pub fn set(&mut self,x:i32,y:i32,z:i32,v:T){let i=self.index(x,y,z);self.data[i]=v;}
}
pub const FLAG_FLUID:i32=1;pub const FLAG_OBSTACLE:i32=2;pub const FLAG_EMPTY:i32=4;

pub fn invert_check_fluid(flags:&Grid<i32>)->Grid<bool>{let mut g=Grid::new(flags.size,false);for i in 0..flags.data.len(){g.data[i]=flags.data[i]&FLAG_FLUID==0;}g}
pub fn grid_sum_sqr(g:&Grid<Real>)->Real{g.data.iter().map(|v|v*v).sum()}
pub fn grid_norm(g:&Grid<Real>)->Real{grid_sum_sqr(g).sqrt()}
pub fn curl_op(v:&Grid<Vec3>)->Grid<Vec3>{let mut o=Grid::new(v.size,Vec3::default());for z in 0..v.size.z{for y in 0..v.size.y{for x in 0..v.size.x{
 let dvdy=(*v.get(x,y+1,z)-*v.get(x,y-1,z))*0.5;let dvdz=(*v.get(x,y,z+1)-*v.get(x,y,z-1))*0.5;let dvdx=(*v.get(x+1,y,z)-*v.get(x-1,y,z))*0.5;
 o.set(x,y,z,Vec3::new(dvdy.z-dvdz.y,dvdz.x-dvdx.z,dvdx.y-dvdy.x));}}}o}
pub fn divergence_op_mac(v:&Grid<Vec3>)->Grid<Real>{let mut o=Grid::new(v.size,0.0);for z in 0..v.size.z{for y in 0..v.size.y{for x in 0..v.size.x{
 o.set(x,y,z,(v.get(x+1,y,z).x-v.get(x,y,z).x)+(v.get(x,y+1,z).y-v.get(x,y,z).y)+(v.get(x,y,z+1).z-v.get(x,y,z).z));}}}o}
pub fn gradient_op(p:&Grid<Real>)->Grid<Vec3>{let mut o=Grid::new(p.size,Vec3::default());for z in 0..p.size.z{for y in 0..p.size.y{for x in 0..p.size.x{
 o.set(x,y,z,Vec3::new((p.get(x+1,y,z)-p.get(x-1,y,z))*0.5,(p.get(x,y+1,z)-p.get(x,y-1,z))*0.5,(p.get(x,y,z+1)-p.get(x,y,z-1))*0.5));}}}o}
pub fn gradient_op_mac(p:&Grid<Real>)->Grid<Vec3>{let mut o=Grid::new(p.size,Vec3::default());for z in 0..p.size.z{for y in 0..p.size.y{for x in 0..p.size.x{
 o.set(x,y,z,Vec3::new(p.get(x,y,z)-p.get(x-1,y,z),p.get(x,y,z)-p.get(x,y-1,z),p.get(x,y,z)-p.get(x,y,z-1)));}}}o}
pub fn laplace_op(p:&Grid<Real>)->Grid<Real>{let mut o=Grid::new(p.size,0.0);for z in 0..p.size.z{for y in 0..p.size.y{for x in 0..p.size.x{
 o.set(x,y,z,p.get(x+1,y,z)+p.get(x-1,y,z)+p.get(x,y+1,z)+p.get(x,y-1,z)+p.get(x,y,z+1)+p.get(x,y,z-1)-6.0*p.get(x,y,z));}}}o}
pub fn curvature_op(phi:&Grid<Real>)->Grid<Real>{let g=gradient_op(phi);let mut n=Grid::new(phi.size,Vec3::default());for i in 0..g.data.len(){n.data[i]=g.data[i].normalized();}divergence_op_mac(&n)}
pub fn get_component(v:&Grid<Vec3>,c:usize)->Grid<Real>{let mut o=Grid::new(v.size,0.0);for i in 0..v.data.len(){o.data[i]=v.data[i].get(c);}o}
pub fn get_shifted_component(v:&Grid<Vec3>,c:usize,shift:Vec3i)->Grid<Real>{let mut o=Grid::new(v.size,0.0);for z in 0..v.size.z{for y in 0..v.size.y{for x in 0..v.size.x{o.set(x,y,z,v.get(x+shift.x,y+shift.y,z+shift.z).get(c));}}}o}
pub fn set_component(v:&mut Grid<Vec3>,c:usize,src:&Grid<Real>){for i in 0..v.data.len().min(src.data.len()){match c{0=>v.data[i].x=src.data[i],1=>v.data[i].y=src.data[i],_=>v.data[i].z=src.data[i]}}}
pub fn get_centered(mac:&Grid<Vec3>)->Grid<Vec3>{let mut o=Grid::new(mac.size,Vec3::default());for z in 0..mac.size.z{for y in 0..mac.size.y{for x in 0..mac.size.x{
 o.set(x,y,z,Vec3::new((mac.get(x,y,z).x+mac.get(x+1,y,z).x)*0.5,(mac.get(x,y,z).y+mac.get(x,y+1,z).y)*0.5,(mac.get(x,y,z).z+mac.get(x,y,z+1).z)*0.5));}}}o}
pub fn get_mac(centered:&Grid<Vec3>)->Grid<Vec3>{let mut o=Grid::new(centered.size,Vec3::default());for z in 0..centered.size.z{for y in 0..centered.size.y{for x in 0..centered.size.x{
 o.set(x,y,z,Vec3::new((centered.get(x,y,z).x+centered.get(x-1,y,z).x)*0.5,(centered.get(x,y,z).y+centered.get(x,y-1,z).y)*0.5,(centered.get(x,y,z).z+centered.get(x,y,z-1).z)*0.5));}}}o}
pub fn fill_in_boundary(g:&mut Grid<Real>,flags:&Grid<i32>){let src=g.clone();for z in 0..g.size.z{for y in 0..g.size.y{for x in 0..g.size.x{
 if flags.get(x,y,z)&FLAG_FLUID==0{let mut s=0.0;let mut n=0;for(dz,dy,dx)in[(0,0,1),(0,0,-1),(0,1,0),(0,-1,0),(1,0,0),(-1,0,0)]{if flags.get(x+dx,y+dy,z+dz)&FLAG_FLUID!=0{s+=src.get(x+dx,y+dy,z+dz);n+=1;}}if n>0{g.set(x,y,z,s/n as Real);}}}}}
#[cfg(test)]mod tests{use super::*;#[test]fn ops(){let mut p=Grid::new(Vec3i::new(3,3,3),0.0);p.set(1,1,1,6.0);assert_eq!(*laplace_op(&p).get(1,1,1),-36.0);assert!(grid_norm(&p)>0.0);}}
