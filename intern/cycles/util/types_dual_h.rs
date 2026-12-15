//! Rust conversion of upstream Blender file `intern/cycles/util/types_dual.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_dual.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 233;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Dual number: value + derivative, for forward-mode differentiation.
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Dual<T>{pub value:T,pub deriv:T}
pub type Dual1=Dual<f32>;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub type Dual2=Dual<Float2>; pub type Dual3=Dual<Float3>; pub type Dual4=Dual<Float4>;
impl Dual1{
 pub fn new(value:f32,deriv:f32)->Self{Self{value,deriv}}
 pub fn constant(v:f32)->Self{Self::new(v,0.0)}
 pub fn variable(v:f32)->Self{Self::new(v,1.0)}
 pub fn sqrt(self)->Self{let s=self.value.sqrt();Self::new(s,self.deriv/(2.0*s))}
 pub fn sin(self)->Self{Self::new(self.value.sin(),self.deriv*self.value.cos())}
 pub fn cos(self)->Self{Self::new(self.value.cos(),-self.deriv*self.value.sin())}
 pub fn exp(self)->Self{let e=self.value.exp();Self::new(e,self.deriv*e)}
 pub fn log(self)->Self{Self::new(self.value.ln(),self.deriv/self.value)}
 pub fn powf(self,p:f32)->Self{Self::new(self.value.powf(p),self.deriv*p*self.value.powf(p-1.0))}
 pub fn abs(self)->Self{Self::new(self.value.abs(),self.deriv*self.value.signum())}
 pub fn recip(self)->Self{Self::new(1.0/self.value,-self.deriv/(self.value*self.value))}}
impl std::ops::Add for Dual1{type Output=Self;fn add(self,o:Self)->Self{
 Self::new(self.value+o.value,self.deriv+o.deriv)}}
impl std::ops::Sub for Dual1{type Output=Self;fn sub(self,o:Self)->Self{
 Self::new(self.value-o.value,self.deriv-o.deriv)}}
impl std::ops::Mul for Dual1{type Output=Self;fn mul(self,o:Self)->Self{
 Self::new(self.value*o.value,self.deriv*o.value+self.value*o.deriv)}}
impl std::ops::Div for Dual1{type Output=Self;fn div(self,o:Self)->Self{
 Self::new(self.value/o.value,(self.deriv*o.value-self.value*o.deriv)/(o.value*o.value))}}
impl std::ops::Neg for Dual1{type Output=Self;fn neg(self)->Self{Self::new(-self.value,-self.deriv)}}
impl std::ops::Add<f32> for Dual1{type Output=Self;fn add(self,s:f32)->Self{Self::new(self.value+s,self.deriv)}}
impl std::ops::Mul<f32> for Dual1{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.value*s,self.deriv*s)}}
pub trait IsDual{const VALUE:bool;}
impl IsDual for f32{const VALUE:bool=false;}
impl<T> IsDual for Dual<T>{const VALUE:bool=true;}
pub fn dual3_dot(a:Dual3,b:Dual3)->Dual1{
 let v=a.value.x*b.value.x+a.value.y*b.value.y+a.value.z*b.value.z;
 let d=a.deriv.x*b.value.x+a.value.x*b.deriv.x+a.deriv.y*b.value.y+a.value.y*b.deriv.y
      +a.deriv.z*b.value.z+a.value.z*b.deriv.z;
 Dual1::new(v,d)}
pub fn make_dual3(x:Dual1,y:Dual1,z:Dual1)->Dual3{
 Dual{value:Float3{x:x.value,y:y.value,z:z.value},deriv:Float3{x:x.deriv,y:y.deriv,z:z.deriv}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let x=Dual1::variable(3.0);let y=x*x+Dual1::constant(1.0);
 assert_eq!(y.value,10.0);assert_eq!(y.deriv,6.0);assert!(<Dual1 as IsDual>::VALUE);}}
