//! Rust equivalent of upstream `intern/cycles/util/math_float4.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_float4.h";
pub const ORIGINAL_LINES: u32 = 674;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,Div,DivAssign,Mul,MulAssign,Neg,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32,}
pub fn make_float4(x:f32,y:f32,z:f32,w:f32)->Float4{Float4{x,y,z,w}}
impl Float4{
 pub fn splat(v:f32)->Self{Self{x:v,y:v,z:v,w:v}}
 pub fn to_array(self)->[f32;4]{[self.x,self.y,self.z,self.w]}
 pub fn from_array(a:[f32;4])->Self{Self{x:a[0],y:a[1],z:a[2],w:a[3]}}
 pub fn map(self,f:impl Fn(f32)->f32)->Self{Self::from_array(self.to_array().map(f))}
 pub fn zip(self,o:Self,f:impl Fn(f32,f32)->f32)->Self{let(a,b)=(self.to_array(),o.to_array());Self::from_array(std::array::from_fn(|i|f(a[i],b[i])))}
}
pub fn zero_float4()->Float4{Float4::splat(0.0)}
pub fn one_float4()->Float4{Float4::splat(1.0)}
pub fn make_zero()->Float4{zero_float4()}
impl Neg for Float4{type Output=Self;fn neg(self)->Self{self.map(|v|-v)}}
impl Add for Float4{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a+b)}}
impl Sub for Float4{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a-b)}}
impl Mul for Float4{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a*b)}}
impl Div for Float4{type Output=Self;fn div(self,o:Self)->Self{self.zip(o,|a,b|a/b)}}
impl Add<f32> for Float4{type Output=Self;fn add(self,o:f32)->Self{self.map(|a|a+o)}}
impl Sub<f32> for Float4{type Output=Self;fn sub(self,o:f32)->Self{self.map(|a|a-o)}}
impl Mul<f32> for Float4{type Output=Self;fn mul(self,o:f32)->Self{self.map(|a|a*o)}}
impl Div<f32> for Float4{type Output=Self;fn div(self,o:f32)->Self{self.map(|a|a/o)}}
impl Mul<Float4> for f32{type Output=Float4;fn mul(self,o:Float4)->Float4{o*self}}
impl Div<Float4> for f32{type Output=Float4;fn div(self,o:Float4)->Float4{o.map(|a|self/a)}}
impl AddAssign for Float4{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Float4{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl MulAssign for Float4{fn mul_assign(&mut self,o:Self){*self=*self*o;}}
impl MulAssign<f32> for Float4{fn mul_assign(&mut self,o:f32){*self=*self*o;}}
impl DivAssign for Float4{fn div_assign(&mut self,o:Self){*self=*self/o;}}
impl DivAssign<f32> for Float4{fn div_assign(&mut self,o:f32){*self=*self/o;}}
pub fn dot(a:Float4,b:Float4)->f32{a.to_array().iter().zip(b.to_array()).map(|(x,y)|x*y).sum()}
pub fn len_squared(a:Float4)->f32{dot(a,a)}
pub fn len(a:Float4)->f32{len_squared(a).sqrt()}
pub fn distance(a:Float4,b:Float4)->f32{len(a-b)}
pub fn reduce_add(a:Float4)->f32{a.to_array().iter().sum()}
pub fn average(a:Float4)->f32{reduce_add(a)/4.0}
pub fn reduce_min(a:Float4)->f32{a.to_array().into_iter().fold(f32::INFINITY,|x,y|if y<x{y}else{x})}
pub fn reduce_max(a:Float4)->f32{a.to_array().into_iter().fold(f32::NEG_INFINITY,|x,y|if y>x{y}else{x})}
pub fn is_zero(a:Float4)->bool{a.to_array().iter().all(|v|*v==0.0)}
pub fn isequal(a:Float4,b:Float4)->bool{a==b}
pub fn min(a:Float4,b:Float4)->Float4{a.zip(b,|x,y|if x<y{x}else{y})}
pub fn max(a:Float4,b:Float4)->Float4{a.zip(b,|x,y|if x>y{x}else{y})}
pub fn clamp(a:Float4,mn:Float4,mx:Float4)->Float4{min(max(a,mn),mx)}
pub fn fabs(a:Float4)->Float4{a.map(|v|v.abs())}
pub fn floor(a:Float4)->Float4{a.map(|v|v.floor())}
pub fn saturate(a:Float4)->Float4{clamp(a,zero_float4(),one_float4())}
pub fn interp(a:Float4,b:Float4,t:f32)->Float4{a+(b-a)*t}
pub fn normalize(a:Float4)->Float4{a/len(a)}
pub fn safe_normalize(a:Float4)->Float4{let l=len(a);if l==0.0{zero_float4()}else{a/l}}
pub fn select(mask:[bool;4],a:Float4,b:Float4)->Float4{let(x,y)=(a.to_array(),b.to_array());Float4::from_array(std::array::from_fn(|i|if mask[i]{x[i]}else{y[i]}))}
pub fn mask(mask:[bool;4],a:Float4)->Float4{select(mask,a,zero_float4())}
pub fn power(v:Float4,e:f32)->Float4{v.map(|x|x.powf(e))}
pub fn safe_divide(a:Float4,b:Float4)->Float4{a.zip(b,|x,y|if y!=0.0{x/y}else{0.0})}
pub fn isfinite_safe(a:Float4)->bool{a.to_array().iter().all(|v|v.is_finite())}
pub fn ensure_finite(a:Float4)->Float4{a.map(|v|if v.is_finite(){v}else{0.0})}

use std::ops::BitXor;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int4{pub x:i32,pub y:i32,pub z:i32,pub w:i32}
pub fn cast(a:Float4)->Int4{Int4{x:a.x as i32,y:a.y as i32,z:a.z as i32,w:a.w as i32}}
impl BitXor for Float4{type Output=Self;fn bitxor(self,o:Self)->Self{
 Self::from_array(std::array::from_fn(|i|
  f32::from_bits(self.to_array()[i].to_bits()^o.to_array()[i].to_bits())))}}
pub fn madd(a:Float4,b:Float4,c:Float4)->Float4{a*b+c}
pub fn msub(a:Float4,b:Float4,c:Float4)->Float4{a*b-c}
pub fn sqr(a:Float4)->Float4{a*a}
pub fn sqrt(a:Float4)->Float4{a.map(|v|v.sqrt())}
pub fn cross(a:Float4,b:Float4)->Float4{make_float4(
 a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x,0.0)}
pub fn fmod(a:Float4,b:f32)->Float4{a.map(|v|v%b)}
pub fn floorfrac(x:Float4)->(Float4,Int4){let f=floor(x);
 (x-f,Int4{x:f.x as i32,y:f.y as i32,z:f.z as i32,w:f.w as i32})}
pub fn exp(a:Float4)->Float4{a.map(|v|v.exp())}
pub fn log(a:Float4)->Float4{a.map(|v|v.ln())}
pub fn safe_divide_scalar(a:Float4,b:f32)->Float4{
 if b!=0.0{a/b}else{zero_float4()}}
pub fn shuffle<const I0:usize,const I1:usize,const I2:usize,const I3:usize>
 (a:Float4)->Float4{let v=a.to_array();
 Float4::from_array([v[I0],v[I1],v[I2],v[I3]])}
pub fn shuffle2<const I0:usize,const I1:usize,const I2:usize,const I3:usize>
 (a:Float4,b:Float4)->Float4{let(x,y)=(a.to_array(),b.to_array());
 Float4::from_array([x[I0],x[I1],y[I2],y[I3]])}
pub fn extract<const I:usize>(a:Float4)->f32{a.to_array()[I]}
pub fn load_float4(v:&[f32])->Float4{make_float4(v[0],v[1],v[2],v[3])}
pub fn float4_as_int4(a:Float4)->Int4{Int4{x:a.x.to_bits() as i32,
 y:a.y.to_bits() as i32,z:a.z.to_bits() as i32,w:a.w.to_bits() as i32}}
pub fn int4_as_float4(a:Int4)->Float4{make_float4(
 f32::from_bits(a.x as u32),f32::from_bits(a.y as u32),
 f32::from_bits(a.z as u32),f32::from_bits(a.w as u32))}
pub fn copy_v4_v4(val:Float4)->[f32;4]{val.to_array()}
pub fn lt_mask(a:Float4,b:Float4)->[bool;4]{
 [a.x<b.x,a.y<b.y,a.z<b.z,a.w<b.w]}
pub fn ge_mask(a:Float4,b:Float4)->[bool;4]{
 [a.x>=b.x,a.y>=b.y,a.z>=b.z,a.w>=b.w]}
pub fn gt_mask(a:Float4,b:Float4)->[bool;4]{
 [a.x>b.x,a.y>b.y,a.z>b.z,a.w>b.w]}
pub fn le_mask(a:Float4,b:Float4)->[bool;4]{
 [a.x<=b.x,a.y<=b.y,a.z<=b.z,a.w<=b.w]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_float4(1.0,2.0,3.0,4.0);
  assert_eq!(reduce_add(a),10.0);assert_eq!(shuffle::<3,2,1,0>(a),
   make_float4(4.0,3.0,2.0,1.0));assert_eq!(extract::<2>(a),3.0);
  assert_eq!(cross(a,a).w,0.0);}}
