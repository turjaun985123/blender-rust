//! 3x3 matrix
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/matrixbase.h` (394 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/matrixbase.h";
pub const ORIGINAL_LINES: u32 = 394;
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Matrix3x3{pub m:[[Real;3];3]}
pub type Matrix3x3f=Matrix3x3;
impl Default for Matrix3x3{fn default()->Self{Self::identity()}}
impl Matrix3x3{
 pub fn new(m:[[Real;3];3])->Self{Self{m}}
 pub fn identity()->Self{Self{m:[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]]}}
 pub fn zero()->Self{Self{m:[[0.;3];3]}}
 pub fn from_rows(a:Vec3,b:Vec3,c:Vec3)->Self{Self{m:[[a.x,a.y,a.z],[b.x,b.y,b.z],[c.x,c.y,c.z]]}}
 pub fn transpose(self)->Self{let mut r=Self::zero();for i in 0..3{for j in 0..3{r.m[i][j]=self.m[j][i];}}r}
 pub fn determinant(self)->Real{let m=self.m;m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])-m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])+m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])}
 pub fn inverse(self)->Option<Self>{let d=self.determinant();if d.abs()<1e-12{return None;}let m=self.m;let mut r=Self::zero();
  r.m[0][0]=(m[1][1]*m[2][2]-m[1][2]*m[2][1])/d;r.m[0][1]=(m[0][2]*m[2][1]-m[0][1]*m[2][2])/d;r.m[0][2]=(m[0][1]*m[1][2]-m[0][2]*m[1][1])/d;
  r.m[1][0]=(m[1][2]*m[2][0]-m[1][0]*m[2][2])/d;r.m[1][1]=(m[0][0]*m[2][2]-m[0][2]*m[2][0])/d;r.m[1][2]=(m[0][2]*m[1][0]-m[0][0]*m[1][2])/d;
  r.m[2][0]=(m[1][0]*m[2][1]-m[1][1]*m[2][0])/d;r.m[2][1]=(m[0][1]*m[2][0]-m[0][0]*m[2][1])/d;r.m[2][2]=(m[0][0]*m[1][1]-m[0][1]*m[1][0])/d;Some(r)}
 pub fn trace(self)->Real{self.m[0][0]+self.m[1][1]+self.m[2][2]}
 pub fn mul_vec(self,v:Vec3)->Vec3{Vec3::new(self.m[0][0]*v.x+self.m[0][1]*v.y+self.m[0][2]*v.z,self.m[1][0]*v.x+self.m[1][1]*v.y+self.m[1][2]*v.z,self.m[2][0]*v.x+self.m[2][1]*v.y+self.m[2][2]*v.z)}
 pub fn get(&self,i:usize,j:usize)->Real{self.m[i][j]}
}
impl std::ops::Mul for Matrix3x3{type Output=Self;fn mul(self,o:Self)->Self{let mut r=Self::zero();for i in 0..3{for j in 0..3{for k in 0..3{r.m[i][j]+=self.m[i][k]*o.m[k][j];}}}r}}
impl std::ops::Mul<Real> for Matrix3x3{type Output=Self;fn mul(self,s:Real)->Self{let mut r=self;for i in 0..3{for j in 0..3{r.m[i][j]*=s;}}r}}
impl std::ops::Add for Matrix3x3{type Output=Self;fn add(self,o:Self)->Self{let mut r=self;for i in 0..3{for j in 0..3{r.m[i][j]+=o.m[i][j];}}r}}
pub fn cross_product_matrix(v:Vec3)->Matrix3x3{Matrix3x3{m:[[0.,-v.z,v.y],[v.z,0.,-v.x],[-v.y,v.x,0.]]}}
pub fn outer_product(a:Vec3,b:Vec3)->Matrix3x3{Matrix3x3{m:[[a.x*b.x,a.x*b.y,a.x*b.z],[a.y*b.x,a.y*b.y,a.y*b.z],[a.z*b.x,a.z*b.y,a.z*b.z]]}}
#[cfg(test)]mod tests{use super::*;#[test]fn inv(){let m=Matrix3x3::identity()*2.0;assert_eq!(m.inverse().unwrap().m[0][0],0.5);assert_eq!(cross_product_matrix(Vec3::new(1.,0.,0.)).mul_vec(Vec3::new(0.,1.,0.)),Vec3::new(0.,0.,1.));}}
