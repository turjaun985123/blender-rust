//! Rust equivalent of upstream `intern/cycles/util/math_float2.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_float2.h";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,Div,DivAssign,Mul,MulAssign,Neg,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Float2{pub x:f32,pub y:f32,}
pub fn make_float2(x:f32,y:f32)->Float2{Float2{x,y}}
impl Float2{
 pub fn splat(v:f32)->Self{Self{x:v,y:v}}
 pub fn to_array(self)->[f32;2]{[self.x,self.y]}
 pub fn from_array(a:[f32;2])->Self{Self{x:a[0],y:a[1]}}
 pub fn map(self,f:impl Fn(f32)->f32)->Self{Self::from_array(self.to_array().map(f))}
 pub fn zip(self,o:Self,f:impl Fn(f32,f32)->f32)->Self{let(a,b)=(self.to_array(),o.to_array());Self::from_array(std::array::from_fn(|i|f(a[i],b[i])))}
}
pub fn zero_float2()->Float2{Float2::splat(0.0)}
pub fn one_float2()->Float2{Float2::splat(1.0)}
pub fn make_zero()->Float2{zero_float2()}
impl Neg for Float2{type Output=Self;fn neg(self)->Self{self.map(|v|-v)}}
impl Add for Float2{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a+b)}}
impl Sub for Float2{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a-b)}}
impl Mul for Float2{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a*b)}}
impl Div for Float2{type Output=Self;fn div(self,o:Self)->Self{self.zip(o,|a,b|a/b)}}
impl Add<f32> for Float2{type Output=Self;fn add(self,o:f32)->Self{self.map(|a|a+o)}}
impl Sub<f32> for Float2{type Output=Self;fn sub(self,o:f32)->Self{self.map(|a|a-o)}}
impl Mul<f32> for Float2{type Output=Self;fn mul(self,o:f32)->Self{self.map(|a|a*o)}}
impl Div<f32> for Float2{type Output=Self;fn div(self,o:f32)->Self{self.map(|a|a/o)}}
impl Mul<Float2> for f32{type Output=Float2;fn mul(self,o:Float2)->Float2{o*self}}
impl Div<Float2> for f32{type Output=Float2;fn div(self,o:Float2)->Float2{o.map(|a|self/a)}}
impl AddAssign for Float2{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Float2{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl MulAssign for Float2{fn mul_assign(&mut self,o:Self){*self=*self*o;}}
impl MulAssign<f32> for Float2{fn mul_assign(&mut self,o:f32){*self=*self*o;}}
impl DivAssign for Float2{fn div_assign(&mut self,o:Self){*self=*self/o;}}
impl DivAssign<f32> for Float2{fn div_assign(&mut self,o:f32){*self=*self/o;}}
pub fn dot(a:Float2,b:Float2)->f32{a.to_array().iter().zip(b.to_array()).map(|(x,y)|x*y).sum()}
pub fn len_squared(a:Float2)->f32{dot(a,a)}
pub fn len(a:Float2)->f32{len_squared(a).sqrt()}
pub fn distance(a:Float2,b:Float2)->f32{len(a-b)}
pub fn reduce_add(a:Float2)->f32{a.to_array().iter().sum()}
pub fn average(a:Float2)->f32{reduce_add(a)/2.0}
pub fn reduce_min(a:Float2)->f32{a.to_array().into_iter().fold(f32::INFINITY,|x,y|if y<x{y}else{x})}
pub fn reduce_max(a:Float2)->f32{a.to_array().into_iter().fold(f32::NEG_INFINITY,|x,y|if y>x{y}else{x})}
pub fn is_zero(a:Float2)->bool{a.to_array().iter().all(|v|*v==0.0)}
pub fn isequal(a:Float2,b:Float2)->bool{a==b}
pub fn min(a:Float2,b:Float2)->Float2{a.zip(b,|x,y|if x<y{x}else{y})}
pub fn max(a:Float2,b:Float2)->Float2{a.zip(b,|x,y|if x>y{x}else{y})}
pub fn clamp(a:Float2,mn:Float2,mx:Float2)->Float2{min(max(a,mn),mx)}
pub fn fabs(a:Float2)->Float2{a.map(|v|v.abs())}
pub fn floor(a:Float2)->Float2{a.map(|v|v.floor())}
pub fn saturate(a:Float2)->Float2{clamp(a,zero_float2(),one_float2())}
pub fn interp(a:Float2,b:Float2,t:f32)->Float2{a+(b-a)*t}
pub fn normalize(a:Float2)->Float2{a/len(a)}
pub fn safe_normalize(a:Float2)->Float2{let l=len(a);if l==0.0{zero_float2()}else{a/l}}
pub fn select(mask:[bool;2],a:Float2,b:Float2)->Float2{let(x,y)=(a.to_array(),b.to_array());Float2::from_array(std::array::from_fn(|i|if mask[i]{x[i]}else{y[i]}))}
pub fn mask(mask:[bool;2],a:Float2)->Float2{select(mask,a,zero_float2())}
pub fn power(v:Float2,e:f32)->Float2{v.map(|x|x.powf(e))}
pub fn safe_divide(a:Float2,b:Float2)->Float2{a.zip(b,|x,y|if y!=0.0{x/y}else{0.0})}
pub fn isfinite_safe(a:Float2)->bool{a.to_array().iter().all(|v|v.is_finite())}
pub fn ensure_finite(a:Float2)->Float2{a.map(|v|if v.is_finite(){v}else{0.0})}

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn as_float2(a:Float4)->Float2{make_float2(a.x,a.y)}
pub fn cross(a:Float2,b:Float2)->f32{a.x*b.y-a.y*b.x}
pub fn normalize_len(a:Float2)->(Float2,f32){let l=len(a);(a/l,l)}
pub fn fmod(a:Float2,b:f32)->Float2{a.map(|v|v%b)}
pub fn power2(v:Float2,e:f32)->Float2{power(v,e)}
pub fn copy_v2_v2(val:Float2)->[f32;2]{[val.x,val.y]}
pub fn safe_divide_float2_float(a:Float2,b:f32)->Float2{
 if b!=0.0{a/b}else{zero_float2()}}
pub fn ge_mask(a:Float2,b:Float2)->[bool;2]{[a.x>=b.x,a.y>=b.y]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_float2(3.0,4.0);assert_eq!(len(a),5.0);
  assert_eq!(dot(a,a),25.0);assert_eq!(cross(a,make_float2(1.0,0.0)),-4.0);
  assert_eq!(safe_normalize(zero_float2()),zero_float2());}}
