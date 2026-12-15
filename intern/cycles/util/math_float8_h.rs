//! Rust equivalent of upstream `intern/cycles/util/math_float8.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_float8.h";
pub const ORIGINAL_LINES: u32 = 471;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,BitXor,Div,DivAssign,Mul,MulAssign,Neg,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VFloat8{pub v:[f32;8]}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct VInt8{pub v:[i32;8]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn make_vfloat8(v:[f32;8])->VFloat8{VFloat8{v}}
impl VFloat8{pub fn splat(x:f32)->Self{Self{v:[x;8]}}
 pub fn map(self,f:impl Fn(f32)->f32)->Self{Self{v:self.v.map(f)}}
 pub fn zip(self,o:Self,f:impl Fn(f32,f32)->f32)->Self{
  Self{v:std::array::from_fn(|i|f(self.v[i],o.v[i]))}}}
pub fn zero_vfloat8()->VFloat8{VFloat8::splat(0.0)}
pub fn one_vfloat8()->VFloat8{VFloat8::splat(1.0)}
impl Neg for VFloat8{type Output=Self;fn neg(self)->Self{self.map(|x|-x)}}
impl Add for VFloat8{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a+b)}}
impl Sub for VFloat8{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a-b)}}
impl Mul for VFloat8{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a*b)}}
impl Div for VFloat8{type Output=Self;fn div(self,o:Self)->Self{self.zip(o,|a,b|a/b)}}
impl Add<f32> for VFloat8{type Output=Self;fn add(self,o:f32)->Self{self.map(|a|a+o)}}
impl Sub<f32> for VFloat8{type Output=Self;fn sub(self,o:f32)->Self{self.map(|a|a-o)}}
impl Mul<f32> for VFloat8{type Output=Self;fn mul(self,o:f32)->Self{self.map(|a|a*o)}}
impl Div<f32> for VFloat8{type Output=Self;fn div(self,o:f32)->Self{self.map(|a|a/o)}}
impl Add<VFloat8> for f32{type Output=VFloat8;fn add(self,o:VFloat8)->VFloat8{o+self}}
impl Sub<VFloat8> for f32{type Output=VFloat8;fn sub(self,o:VFloat8)->VFloat8{o.map(|a|self-a)}}
impl Mul<VFloat8> for f32{type Output=VFloat8;fn mul(self,o:VFloat8)->VFloat8{o*self}}
impl Div<VFloat8> for f32{type Output=VFloat8;fn div(self,o:VFloat8)->VFloat8{o.map(|a|self/a)}}
impl AddAssign for VFloat8{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for VFloat8{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl MulAssign for VFloat8{fn mul_assign(&mut self,o:Self){*self=*self*o;}}
impl MulAssign<f32> for VFloat8{fn mul_assign(&mut self,o:f32){*self=*self*o;}}
impl DivAssign<f32> for VFloat8{fn div_assign(&mut self,o:f32){*self=*self/o;}}
impl BitXor for VFloat8{type Output=Self;fn bitxor(self,o:Self)->Self{
 Self{v:std::array::from_fn(|i|f32::from_bits(self.v[i].to_bits()^o.v[i].to_bits()))}}}
pub fn sqrt(a:VFloat8)->VFloat8{a.map(|v|v.sqrt())}
pub fn sqr(a:VFloat8)->VFloat8{a*a}
pub fn is_zero(a:VFloat8)->bool{a.v.iter().all(|v|*v==0.0)}
pub fn reduce_add(a:VFloat8)->f32{a.v.iter().sum()}
pub fn average(a:VFloat8)->f32{reduce_add(a)/8.0}
pub fn min(a:VFloat8,b:VFloat8)->VFloat8{a.zip(b,|x,y|if x<y{x}else{y})}
pub fn max(a:VFloat8,b:VFloat8)->VFloat8{a.zip(b,|x,y|if x>y{x}else{y})}
pub fn clamp(a:VFloat8,mn:VFloat8,mx:VFloat8)->VFloat8{min(max(a,mn),mx)}
pub fn select(mask:VInt8,a:VFloat8,b:VFloat8)->VFloat8{
 VFloat8{v:std::array::from_fn(|i|if mask.v[i]!=0{a.v[i]}else{b.v[i]})}}
pub fn fabs(a:VFloat8)->VFloat8{a.map(|v|v.abs())}
pub fn mix(a:VFloat8,b:VFloat8,t:f32)->VFloat8{a+(b-a)*t}
pub fn mix8(a:VFloat8,b:VFloat8,t:VFloat8)->VFloat8{a+(b-a)*t}
pub fn saturate(a:VFloat8)->VFloat8{clamp(a,zero_vfloat8(),one_vfloat8())}
pub fn exp(a:VFloat8)->VFloat8{a.map(|v|v.exp())}
pub fn log(a:VFloat8)->VFloat8{a.map(|v|v.ln())}
pub fn dot(a:VFloat8,b:VFloat8)->f32{reduce_add(a*b)}
pub fn pow(a:VFloat8,e:f32)->VFloat8{a.map(|v|v.powf(e))}
pub fn reduce_min(a:VFloat8)->f32{a.v.into_iter().fold(f32::INFINITY,f32::min)}
pub fn reduce_max(a:VFloat8)->f32{a.v.into_iter().fold(f32::NEG_INFINITY,f32::max)}
pub fn isequal(a:VFloat8,b:VFloat8)->bool{a==b}
pub fn safe_divide(a:VFloat8,b:VFloat8)->VFloat8{
 a.zip(b,|x,y|if y!=0.0{x/y}else{0.0})}
pub fn safe_divide_scalar(a:VFloat8,b:f32)->VFloat8{
 if b!=0.0{a/b}else{zero_vfloat8()}}
pub fn ensure_finite(a:VFloat8)->VFloat8{a.map(|v|if v.is_finite(){v}else{0.0})}
pub fn isfinite_safe(a:VFloat8)->bool{a.v.iter().all(|v|v.is_finite())}
pub fn cast(a:VFloat8)->VInt8{VInt8{v:a.v.map(|v|v as i32)}}
pub fn low(a:VFloat8)->Float4{Float4{x:a.v[0],y:a.v[1],z:a.v[2],w:a.v[3]}}
pub fn high(a:VFloat8)->Float4{Float4{x:a.v[4],y:a.v[5],z:a.v[6],w:a.v[7]}}
pub fn shuffle<const I:usize>(a:VFloat8)->VFloat8{VFloat8::splat(a.v[I])}
pub fn shuffle2<const I:usize>(a:VFloat8,b:VFloat8)->VFloat8{
 VFloat8{v:[a.v[I],a.v[I],a.v[I],a.v[I],b.v[I],b.v[I],b.v[I],b.v[I]]}}
pub fn extract<const I:usize>(a:VFloat8)->f32{a.v[I]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_vfloat8([1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0]);
  assert_eq!(reduce_add(a),36.0);assert_eq!(low(a).w,4.0);assert_eq!(high(a).x,5.0);
  assert_eq!(extract::<7>(a),8.0);}}
