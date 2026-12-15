//! Rust equivalent of upstream `intern/cycles/util/math_int2.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_int2.h";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,BitAnd,BitAndAssign,BitOr,BitOrAssign,BitXor,BitXorAssign,Mul,Shl,ShlAssign,Shr,ShrAssign,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct Int2{pub x:i32,pub y:i32,}
pub fn make_int2(x:i32,y:i32)->Int2{Int2{x,y}}
impl Int2{pub fn splat(v:i32)->Self{Self{x:v,y:v}}
 pub fn to_array(self)->[i32;2]{[self.x,self.y]}
 pub fn from_array(a:[i32;2])->Self{Self{x:a[0],y:a[1]}}
 pub fn zip(self,o:Self,f:impl Fn(i32,i32)->i32)->Self{let(a,b)=(self.to_array(),o.to_array());Self::from_array(std::array::from_fn(|i|f(a[i],b[i])))}
 pub fn map(self,f:impl Fn(i32)->i32)->Self{Self::from_array(self.to_array().map(f))}}
impl Add for Int2{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_add(b))}}
impl Sub for Int2{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_sub(b))}}
impl Mul for Int2{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_mul(b))}}
impl BitAnd for Int2{type Output=Self;fn bitand(self,o:Self)->Self{self.zip(o,|a,b|a&b)}}
impl BitOr for Int2{type Output=Self;fn bitor(self,o:Self)->Self{self.zip(o,|a,b|a|b)}}
impl BitXor for Int2{type Output=Self;fn bitxor(self,o:Self)->Self{self.zip(o,|a,b|a^b)}}
impl BitAnd<i32> for Int2{type Output=Self;fn bitand(self,o:i32)->Self{self.map(|a|a&o)}}
impl BitOr<i32> for Int2{type Output=Self;fn bitor(self,o:i32)->Self{self.map(|a|a|o)}}
impl BitXor<i32> for Int2{type Output=Self;fn bitxor(self,o:i32)->Self{self.map(|a|a^o)}}
impl Shr<i32> for Int2{type Output=Self;fn shr(self,o:i32)->Self{self.map(|a|a>>o)}}
impl Shl<i32> for Int2{type Output=Self;fn shl(self,o:i32)->Self{self.map(|a|a<<o)}}
impl AddAssign for Int2{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Int2{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl BitAndAssign for Int2{fn bitand_assign(&mut self,o:Self){*self=*self&o;}}
impl BitOrAssign for Int2{fn bitor_assign(&mut self,o:Self){*self=*self|o;}}
impl BitXorAssign for Int2{fn bitxor_assign(&mut self,o:Self){*self=*self^o;}}
impl BitAndAssign<i32> for Int2{fn bitand_assign(&mut self,o:i32){*self=*self&o;}}
impl BitOrAssign<i32> for Int2{fn bitor_assign(&mut self,o:i32){*self=*self|o;}}
impl BitXorAssign<i32> for Int2{fn bitxor_assign(&mut self,o:i32){*self=*self^o;}}
impl ShlAssign<i32> for Int2{fn shl_assign(&mut self,o:i32){*self=*self<<o;}}
impl ShrAssign<i32> for Int2{fn shr_assign(&mut self,o:i32){*self=*self>>o;}}
pub fn min(a:Int2,b:Int2)->Int2{a.zip(b,|x,y|x.min(y))}
pub fn max(a:Int2,b:Int2)->Int2{a.zip(b,|x,y|x.max(y))}
pub fn clamp(a:Int2,mn:Int2,mx:Int2)->Int2{min(max(a,mn),mx)}
pub fn srl(a:Int2,i:i32)->Int2{a.map(|v|((v as u32)>>i) as i32)}
pub fn select(mask:Int2,a:Int2,b:Int2)->Int2{let(m,x,y)=(mask.to_array(),a.to_array(),b.to_array());Int2::from_array(std::array::from_fn(|i|if m[i]!=0{x[i]}else{y[i]}))}

use std::ops::Div;
impl Div for Int2{type Output=Self;fn div(self,o:Self)->Self{
 self.zip(o,|a,b|a/b)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_int2(6,8);let b=make_int2(2,4);
  assert_eq!(a+b,make_int2(8,12));assert_eq!(a/b,make_int2(3,2));
  assert_eq!(a>>1,make_int2(3,4));assert_eq!(a&b,make_int2(2,0));}}
