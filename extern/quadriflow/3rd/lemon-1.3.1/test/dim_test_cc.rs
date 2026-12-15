//! dim2/dim3 point tests: arithmetic, dot/cross, norm, rotation.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/dim_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/dim_test.cc";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written-partial: integer dim2/dim3 instantiations and stream I/O omitted; double point arithmetic, dot/cross/norm/rotation ported";
/// dim2/dim3 point types (lemon/dim2.h, dim3.h) as exercised by the
/// original test: construction, arithmetic, dot/cross, norm, rotation.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Dim2{pub x:f64,pub y:f64}
impl Dim2{
    pub fn new(x:f64,y:f64)->Self{Self{x,y}}
    pub fn dot(&self,o:Dim2)->f64{self.x*o.x+self.y*o.y}
    pub fn cross(&self,o:Dim2)->f64{self.x*o.y-self.y*o.x}
    pub fn norm_square(&self)->f64{self.dot(*self)}
    pub fn norm(&self)->f64{self.norm_square().sqrt()}
    /// Rotate by angle (radians), counterclockwise.
    pub fn rotate(&self,angle:f64)->Dim2{
        let (c,s)=(angle.cos(),angle.sin());
        Dim2::new(c*self.x-s*self.y,s*self.x+c*self.y)}
    pub fn rotate90(&self)->Dim2{Dim2::new(-self.y,self.x)}
}
impl std::ops::Add for Dim2{type Output=Self;
    fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}}
impl std::ops::Sub for Dim2{type Output=Self;
    fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}}
impl std::ops::Neg for Dim2{type Output=Self;
    fn neg(self)->Self{Self::new(-self.x,-self.y)}}
impl std::ops::Mul<f64> for Dim2{type Output=Self;
    fn mul(self,k:f64)->Self{Self::new(self.x*k,self.y*k)}}
impl std::ops::Div<f64> for Dim2{type Output=Self;
    fn div(self,k:f64)->Self{Self::new(self.x/k,self.y/k)}}
impl std::ops::AddAssign for Dim2{
    fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Dim2{
    fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl std::ops::MulAssign<f64> for Dim2{
    fn mul_assign(&mut self,k:f64){*self=*self*k;}}
impl std::ops::DivAssign<f64> for Dim2{
    fn div_assign(&mut self,k:f64){*self=*self/k;}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Dim3{pub x:f64,pub y:f64,pub z:f64}
impl Dim3{
    pub fn new(x:f64,y:f64,z:f64)->Self{Self{x,y,z}}
    pub fn dot(&self,o:Dim3)->f64{self.x*o.x+self.y*o.y+self.z*o.z}
    pub fn cross(&self,o:Dim3)->Dim3{Dim3::new(
        self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
    pub fn norm_square(&self)->f64{self.dot(*self)}
    pub fn norm(&self)->f64{self.norm_square().sqrt()}
}
impl std::ops::Add for Dim3{type Output=Self;
    fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Dim3{type Output=Self;
    fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Neg for Dim3{type Output=Self;
    fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}}
impl std::ops::Mul<f64> for Dim3{type Output=Self;
    fn mul(self,k:f64)->Self{Self::new(self.x*k,self.y*k,self.z*k)}}
impl std::ops::Div<f64> for Dim3{type Output=Self;
    fn div(self,k:f64)->Self{Self::new(self.x/k,self.y/k,self.z/k)}}
fn approx(a:f64,b:f64)->bool{(a-b).abs()<1e-12}
pub fn main()->i32{
    let a=Dim2::new(1.0,2.0);let b=Dim2::new(3.0,-1.0);
    let mut ok=a+b==Dim2::new(4.0,1.0)&&a-b==Dim2::new(-2.0,3.0)
        &&-a==Dim2::new(-1.0,-2.0)&&a*2.0==Dim2::new(2.0,4.0)
        &&a/2.0==Dim2::new(0.5,1.0)
        &&approx(a.dot(b),1.0)&&approx(a.cross(b),-7.0)
        &&approx(a.norm_square(),5.0)&&approx(a.norm(),5.0f64.sqrt())
        &&a.rotate90()==Dim2::new(-2.0,1.0)
        &&approx(a.rotate(std::f64::consts::FRAC_PI_2).x,-2.0)
        &&approx(a.rotate(std::f64::consts::FRAC_PI_2).y,1.0);
    let mut c=a;c+=b;c-=b;c*=3.0;c/=3.0;ok=ok&&c==a;
    let u=Dim3::new(1.0,0.0,0.0);let v=Dim3::new(0.0,1.0,0.0);
    ok=ok&&u.cross(v)==Dim3::new(0.0,0.0,1.0)
        &&approx(u.dot(v),0.0)&&approx((u+v).norm(),2.0f64.sqrt())
        &&u+v==Dim3::new(1.0,1.0,0.0)&&-u==Dim3::new(-1.0,0.0,0.0);
    if ok{0}else{1}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn dim(){assert_eq!(main(),0);}}
