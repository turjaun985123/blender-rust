//! Rust equivalent of upstream `intern/cycles/util/math_int3.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_int3.h";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,BitAnd,BitAndAssign,BitOr,BitOrAssign,BitXor,BitXorAssign,Mul,Shl,ShlAssign,Shr,ShrAssign,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct Int3{pub x:i32,pub y:i32,pub z:i32,}
pub fn make_int3(x:i32,y:i32,z:i32)->Int3{Int3{x,y,z}}
impl Int3{pub fn splat(v:i32)->Self{Self{x:v,y:v,z:v}}
 pub fn to_array(self)->[i32;3]{[self.x,self.y,self.z]}
 pub fn from_array(a:[i32;3])->Self{Self{x:a[0],y:a[1],z:a[2]}}
 pub fn zip(self,o:Self,f:impl Fn(i32,i32)->i32)->Self{let(a,b)=(self.to_array(),o.to_array());Self::from_array(std::array::from_fn(|i|f(a[i],b[i])))}
 pub fn map(self,f:impl Fn(i32)->i32)->Self{Self::from_array(self.to_array().map(f))}}
impl Add for Int3{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_add(b))}}
impl Sub for Int3{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_sub(b))}}
impl Mul for Int3{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_mul(b))}}
impl BitAnd for Int3{type Output=Self;fn bitand(self,o:Self)->Self{self.zip(o,|a,b|a&b)}}
impl BitOr for Int3{type Output=Self;fn bitor(self,o:Self)->Self{self.zip(o,|a,b|a|b)}}
impl BitXor for Int3{type Output=Self;fn bitxor(self,o:Self)->Self{self.zip(o,|a,b|a^b)}}
impl BitAnd<i32> for Int3{type Output=Self;fn bitand(self,o:i32)->Self{self.map(|a|a&o)}}
impl BitOr<i32> for Int3{type Output=Self;fn bitor(self,o:i32)->Self{self.map(|a|a|o)}}
impl BitXor<i32> for Int3{type Output=Self;fn bitxor(self,o:i32)->Self{self.map(|a|a^o)}}
impl Shr<i32> for Int3{type Output=Self;fn shr(self,o:i32)->Self{self.map(|a|a>>o)}}
impl Shl<i32> for Int3{type Output=Self;fn shl(self,o:i32)->Self{self.map(|a|a<<o)}}
impl AddAssign for Int3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Int3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl BitAndAssign for Int3{fn bitand_assign(&mut self,o:Self){*self=*self&o;}}
impl BitOrAssign for Int3{fn bitor_assign(&mut self,o:Self){*self=*self|o;}}
impl BitXorAssign for Int3{fn bitxor_assign(&mut self,o:Self){*self=*self^o;}}
impl BitAndAssign<i32> for Int3{fn bitand_assign(&mut self,o:i32){*self=*self&o;}}
impl BitOrAssign<i32> for Int3{fn bitor_assign(&mut self,o:i32){*self=*self|o;}}
impl BitXorAssign<i32> for Int3{fn bitxor_assign(&mut self,o:i32){*self=*self^o;}}
impl ShlAssign<i32> for Int3{fn shl_assign(&mut self,o:i32){*self=*self<<o;}}
impl ShrAssign<i32> for Int3{fn shr_assign(&mut self,o:i32){*self=*self>>o;}}
pub fn min(a:Int3,b:Int3)->Int3{a.zip(b,|x,y|x.min(y))}
pub fn max(a:Int3,b:Int3)->Int3{a.zip(b,|x,y|x.max(y))}
pub fn clamp(a:Int3,mn:Int3,mx:Int3)->Int3{min(max(a,mn),mx)}
pub fn srl(a:Int3,i:i32)->Int3{a.map(|v|((v as u32)>>i) as i32)}
pub fn select(mask:Int3,a:Int3,b:Int3)->Int3{let(m,x,y)=(mask.to_array(),a.to_array(),b.to_array());Int3::from_array(std::array::from_fn(|i|if m[i]!=0{x[i]}else{y[i]}))}

pub fn clamp_scalar(a:Int3,mn:i32,mx:i32)->Int3{a.map(|v|v.clamp(mn,mx))}
pub fn clamp_mixed(a:Int3,mn:Int3,mx:i32)->Int3{
 Int3{x:a.x.clamp(mn.x,mx),y:a.y.clamp(mn.y,mx),z:a.z.clamp(mn.z,mx)}}
pub fn all_less(a:Int3,b:Int3)->bool{a.x<b.x&&a.y<b.y&&a.z<b.z}
pub fn all(a:Int3)->bool{a.x!=0&&a.y!=0&&a.z!=0}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_int3(1,5,3);
  assert_eq!(clamp_scalar(a,2,4),make_int3(2,4,3));
  assert!(all(a)&&all_less(make_int3(0,0,0),a));}}
