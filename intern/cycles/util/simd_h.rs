//! Rust conversion of upstream Blender file `intern/cycles/util/simd.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/simd.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 503;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: hardware SSE/NEON intrinsics and MXCSR/FPCR flush-to-zero; lane semantics modelled scalarly";

// 4-lane SIMD value types with scalar lane semantics (portable stand-in for
// the SSE/NEON wrapper classes). Marker types mirror upstream tags.
#[derive(Clone,Copy,Debug)] pub struct TrueTy; #[derive(Clone,Copy,Debug)] pub struct FalseTy;
#[derive(Clone,Copy,Debug)] pub struct ZeroTy; #[derive(Clone,Copy,Debug)] pub struct OneTy;
#[derive(Clone,Copy,Debug)] pub struct NegInfTy; #[derive(Clone,Copy,Debug)] pub struct PosInfTy;
#[derive(Clone,Copy,Debug)] pub struct StepTy;
pub const TRUE:TrueTy=TrueTy; pub const FALSE:FalseTy=FalseTy;
pub const ZERO:ZeroTy=ZeroTy; pub const ONE:OneTy=OneTy;
/// RAII flush-to-zero guard; hardware mode setting omitted in this port.
pub struct ScopedFlushToZero{active:bool}
impl ScopedFlushToZero{pub fn new()->Self{Self{active:true}}pub fn is_active(&self)->bool{self.active}}
impl Default for ScopedFlushToZero{fn default()->Self{Self::new()}}
#[derive(Clone,Copy,Debug,Default,PartialEq)] #[repr(align(16))]
pub struct Ssef{pub v:[f32;4]}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] #[repr(align(16))]
pub struct Ssei{pub v:[i32;4]}
impl Ssef{
 pub fn new(x:f32,y:f32,z:f32,w:f32)->Self{Self{v:[x,y,z,w]}}
 pub fn splat(s:f32)->Self{Self{v:[s;4]}}
 pub fn zero()->Self{Self::splat(0.0)} pub fn one()->Self{Self::splat(1.0)}
 pub fn from_zero(_:ZeroTy)->Self{Self::zero()} pub fn from_one(_:OneTy)->Self{Self::one()}
 pub fn load(p:&[f32;4])->Self{Self{v:*p}} pub fn store(&self)->[f32;4]{self.v}
 pub fn x(&self)->f32{self.v[0]} pub fn y(&self)->f32{self.v[1]}
 pub fn z(&self)->f32{self.v[2]} pub fn w(&self)->f32{self.v[3]}
 pub fn map<F:Fn(f32)->f32>(self,f:F)->Self{Self{v:[f(self.v[0]),f(self.v[1]),f(self.v[2]),f(self.v[3])]}}
 pub fn zip<F:Fn(f32,f32)->f32>(self,o:Self,f:F)->Self{
  Self{v:[f(self.v[0],o.v[0]),f(self.v[1],o.v[1]),f(self.v[2],o.v[2]),f(self.v[3],o.v[3])]}}
 pub fn min(self,o:Self)->Self{self.zip(o,|a,b|a.min(b))}
 pub fn max(self,o:Self)->Self{self.zip(o,|a,b|a.max(b))}
 pub fn abs(self)->Self{self.map(|a|a.abs())}
 pub fn sqrt(self)->Self{self.map(|a|a.sqrt())}
 pub fn rsqrt(self)->Self{self.map(|a|1.0/a.sqrt())}
 pub fn floor(self)->Self{self.map(|a|a.floor())}
 pub fn ceil(self)->Self{self.map(|a|a.ceil())}
 pub fn shuffle<const I0:usize,const I1:usize,const I2:usize,const I3:usize>(self)->Self{
  Self{v:[self.v[I0],self.v[I1],self.v[I2],self.v[I3]]}}
 pub fn dot(self,o:Self)->f32{self.v.iter().zip(o.v.iter()).map(|(a,b)|a*b).sum()}
 pub fn reduce_add(self)->f32{self.v.iter().sum()}
 pub fn reduce_min(self)->f32{self.v.iter().copied().fold(f32::INFINITY,f32::min)}
 pub fn reduce_max(self)->f32{self.v.iter().copied().fold(f32::NEG_INFINITY,f32::max)}
 pub fn cmp_lt(self,o:Self)->Ssei{let mut r=[0i32;4];
  for i in 0..4{if self.v[i]<o.v[i]{r[i]=-1;}} Ssei{v:r}}
 pub fn cmp_eq(self,o:Self)->Ssei{let mut r=[0i32;4];
  for i in 0..4{if self.v[i]==o.v[i]{r[i]=-1;}} Ssei{v:r}}
 pub fn blend(self,o:Self,mask:Ssei)->Self{let mut r=[0.0f32;4];
  for i in 0..4{r[i]=if mask.v[i]!=0{o.v[i]}else{self.v[i]};} Self{v:r}}
 pub fn to_int(self)->Ssei{Ssei{v:[self.v[0] as i32,self.v[1] as i32,self.v[2] as i32,self.v[3] as i32]}}}
impl std::ops::Add for Ssef{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a+b)}}
impl std::ops::Sub for Ssef{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a-b)}}
impl std::ops::Mul for Ssef{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a*b)}}
impl std::ops::Div for Ssef{type Output=Self;fn div(self,o:Self)->Self{self.zip(o,|a,b|a/b)}}
impl std::ops::Neg for Ssef{type Output=Self;fn neg(self)->Self{self.map(|a|-a)}}
impl Ssei{
 pub fn new(x:i32,y:i32,z:i32,w:i32)->Self{Self{v:[x,y,z,w]}}
 pub fn splat(s:i32)->Self{Self{v:[s;4]}}
 pub fn to_float(self)->Ssef{Ssef{v:[self.v[0] as f32,self.v[1] as f32,self.v[2] as f32,self.v[3] as f32]}}
 pub fn bit_and(self,o:Self)->Self{Self{v:[self.v[0]&o.v[0],self.v[1]&o.v[1],self.v[2]&o.v[2],self.v[3]&o.v[3]]}}
 pub fn bit_or(self,o:Self)->Self{Self{v:[self.v[0]|o.v[0],self.v[1]|o.v[1],self.v[2]|o.v[2],self.v[3]|o.v[3]]}}
 pub fn bit_xor(self,o:Self)->Self{Self{v:[self.v[0]^o.v[0],self.v[1]^o.v[1],self.v[2]^o.v[2],self.v[3]^o.v[3]]}}}
impl std::ops::Add for Ssei{type Output=Self;fn add(self,o:Self)->Self{
 Self{v:[self.v[0]+o.v[0],self.v[1]+o.v[1],self.v[2]+o.v[2],self.v[3]+o.v[3]]}}}
impl std::ops::Sub for Ssei{type Output=Self;fn sub(self,o:Self)->Self{
 Self{v:[self.v[0]-o.v[0],self.v[1]-o.v[1],self.v[2]-o.v[2],self.v[3]-o.v[3]]}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Ssef::new(1.0,2.0,3.0,4.0);
 assert_eq!((a+a).reduce_add(),20.0);assert_eq!(a.shuffle::<3,2,1,0>().x(),4.0);
 assert_eq!(a.dot(Ssef::one()),10.0);}}
