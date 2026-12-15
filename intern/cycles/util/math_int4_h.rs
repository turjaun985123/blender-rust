//! Rust equivalent of upstream `intern/cycles/util/math_int4.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_int4.h";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,BitAnd,BitAndAssign,BitOr,BitOrAssign,BitXor,BitXorAssign,Mul,Shl,ShlAssign,Shr,ShrAssign,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct Int4{pub x:i32,pub y:i32,pub z:i32,pub w:i32,}
pub fn make_int4(x:i32,y:i32,z:i32,w:i32)->Int4{Int4{x,y,z,w}}
impl Int4{pub fn splat(v:i32)->Self{Self{x:v,y:v,z:v,w:v}}
 pub fn to_array(self)->[i32;4]{[self.x,self.y,self.z,self.w]}
 pub fn from_array(a:[i32;4])->Self{Self{x:a[0],y:a[1],z:a[2],w:a[3]}}
 pub fn zip(self,o:Self,f:impl Fn(i32,i32)->i32)->Self{let(a,b)=(self.to_array(),o.to_array());Self::from_array(std::array::from_fn(|i|f(a[i],b[i])))}
 pub fn map(self,f:impl Fn(i32)->i32)->Self{Self::from_array(self.to_array().map(f))}}
impl Add for Int4{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_add(b))}}
impl Sub for Int4{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_sub(b))}}
impl Mul for Int4{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_mul(b))}}
impl BitAnd for Int4{type Output=Self;fn bitand(self,o:Self)->Self{self.zip(o,|a,b|a&b)}}
impl BitOr for Int4{type Output=Self;fn bitor(self,o:Self)->Self{self.zip(o,|a,b|a|b)}}
impl BitXor for Int4{type Output=Self;fn bitxor(self,o:Self)->Self{self.zip(o,|a,b|a^b)}}
impl BitAnd<i32> for Int4{type Output=Self;fn bitand(self,o:i32)->Self{self.map(|a|a&o)}}
impl BitOr<i32> for Int4{type Output=Self;fn bitor(self,o:i32)->Self{self.map(|a|a|o)}}
impl BitXor<i32> for Int4{type Output=Self;fn bitxor(self,o:i32)->Self{self.map(|a|a^o)}}
impl Shr<i32> for Int4{type Output=Self;fn shr(self,o:i32)->Self{self.map(|a|a>>o)}}
impl Shl<i32> for Int4{type Output=Self;fn shl(self,o:i32)->Self{self.map(|a|a<<o)}}
impl AddAssign for Int4{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for Int4{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl BitAndAssign for Int4{fn bitand_assign(&mut self,o:Self){*self=*self&o;}}
impl BitOrAssign for Int4{fn bitor_assign(&mut self,o:Self){*self=*self|o;}}
impl BitXorAssign for Int4{fn bitxor_assign(&mut self,o:Self){*self=*self^o;}}
impl BitAndAssign<i32> for Int4{fn bitand_assign(&mut self,o:i32){*self=*self&o;}}
impl BitOrAssign<i32> for Int4{fn bitor_assign(&mut self,o:i32){*self=*self|o;}}
impl BitXorAssign<i32> for Int4{fn bitxor_assign(&mut self,o:i32){*self=*self^o;}}
impl ShlAssign<i32> for Int4{fn shl_assign(&mut self,o:i32){*self=*self<<o;}}
impl ShrAssign<i32> for Int4{fn shr_assign(&mut self,o:i32){*self=*self>>o;}}
pub fn min(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|x.min(y))}
pub fn max(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|x.max(y))}
pub fn clamp(a:Int4,mn:Int4,mx:Int4)->Int4{min(max(a,mn),mx)}
pub fn srl(a:Int4,i:i32)->Int4{a.map(|v|((v as u32)>>i) as i32)}
pub fn select(mask:Int4,a:Int4,b:Int4)->Int4{let(m,x,y)=(mask.to_array(),a.to_array(),b.to_array());Int4::from_array(std::array::from_fn(|i|if m[i]!=0{x[i]}else{y[i]}))}

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct FloatVec{pub v:[f32;4]}
pub fn lt_mask(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|if x<y{-1}else{0})}
pub fn lt_scalar_mask(a:Int4,b:i32)->Int4{a.map(|x|if x<b{-1}else{0})}
pub fn gt_mask(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|if x>y{-1}else{0})}
pub fn eq_mask(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|if x==y{-1}else{0})}
pub fn eq_scalar_mask(a:Int4,b:i32)->Int4{a.map(|x|if x==b{-1}else{0})}
pub fn ge_mask(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|if x>=y{-1}else{0})}
pub fn ge_scalar_mask(a:Int4,b:i32)->Int4{a.map(|x|if x>=b{-1}else{0})}
pub fn andnot(a:Int4,b:Int4)->Int4{a.zip(b,|x,y|x&!y)}
pub fn shuffle<const I:usize>(a:Int4)->Int4{Int4::splat(a.to_array()[I])}
pub fn shuffle2<const I:usize>(a:Int4,b:Int4)->Int4{
 let(x,y)=(a.to_array(),b.to_array());
 Int4::from_array(std::array::from_fn(|i|if i<4/2{x[I]}else{y[I]}))}

pub fn load_int4(v:&[i32])->Int4{make_int4(v[0],v[1],v[2],v[3])}
pub fn cast(a:Int4)->FloatVec{FloatVec{v:a.to_array().map(|x|x as f32)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_int4(1,2,3,4);
  assert_eq!(srl(make_int4(-8,8,0,0),2).x,0x3fff_ffffu32 as i32);
  assert_eq!(shuffle::<2>(a),Int4::splat(3));
  assert_eq!(lt_scalar_mask(a,3),make_int4(-1,-1,0,0));
  assert_eq!(cast(a).v,[1.0,2.0,3.0,4.0]);}}
