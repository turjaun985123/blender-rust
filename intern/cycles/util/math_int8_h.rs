//! Rust equivalent of upstream `intern/cycles/util/math_int8.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/math_int8.h";
pub const ORIGINAL_LINES: u32 = 353;
pub const STATUS: &str = "written";

use std::ops::{Add,AddAssign,BitAnd,BitAndAssign,BitOr,BitOrAssign,BitXor,
 BitXorAssign,Mul,Shl,ShlAssign,Shr,ShrAssign,Sub,SubAssign};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct VInt8{pub v:[i32;8]}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VFloat8{pub v:[f32;8]}
pub fn make_vint8(v:[i32;8])->VInt8{VInt8{v}}
impl VInt8{pub fn splat(x:i32)->Self{Self{v:[x;8]}}
 pub fn map(self,f:impl Fn(i32)->i32)->Self{Self{v:self.v.map(f)}}
 pub fn zip(self,o:Self,f:impl Fn(i32,i32)->i32)->Self{
  Self{v:std::array::from_fn(|i|f(self.v[i],o.v[i]))}}}
impl Add for VInt8{type Output=Self;fn add(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_add(b))}}
impl Sub for VInt8{type Output=Self;fn sub(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_sub(b))}}
impl Mul for VInt8{type Output=Self;fn mul(self,o:Self)->Self{self.zip(o,|a,b|a.wrapping_mul(b))}}
impl BitAnd for VInt8{type Output=Self;fn bitand(self,o:Self)->Self{self.zip(o,|a,b|a&b)}}
impl BitOr for VInt8{type Output=Self;fn bitor(self,o:Self)->Self{self.zip(o,|a,b|a|b)}}
impl BitXor for VInt8{type Output=Self;fn bitxor(self,o:Self)->Self{self.zip(o,|a,b|a^b)}}
impl BitAnd<i32> for VInt8{type Output=Self;fn bitand(self,o:i32)->Self{self.map(|a|a&o)}}
impl BitOr<i32> for VInt8{type Output=Self;fn bitor(self,o:i32)->Self{self.map(|a|a|o)}}
impl BitXor<i32> for VInt8{type Output=Self;fn bitxor(self,o:i32)->Self{self.map(|a|a^o)}}
impl Shr<i32> for VInt8{type Output=Self;fn shr(self,o:i32)->Self{self.map(|a|a>>o)}}
impl Shl<i32> for VInt8{type Output=Self;fn shl(self,o:i32)->Self{self.map(|a|a<<o)}}
impl AddAssign for VInt8{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl SubAssign for VInt8{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
impl BitAndAssign for VInt8{fn bitand_assign(&mut self,o:Self){*self=*self&o;}}
impl BitOrAssign for VInt8{fn bitor_assign(&mut self,o:Self){*self=*self|o;}}
impl BitXorAssign for VInt8{fn bitxor_assign(&mut self,o:Self){*self=*self^o;}}
impl BitAndAssign<i32> for VInt8{fn bitand_assign(&mut self,o:i32){*self=*self&o;}}
impl BitOrAssign<i32> for VInt8{fn bitor_assign(&mut self,o:i32){*self=*self|o;}}
impl BitXorAssign<i32> for VInt8{fn bitxor_assign(&mut self,o:i32){*self=*self^o;}}
impl ShlAssign<i32> for VInt8{fn shl_assign(&mut self,o:i32){*self=*self<<o;}}
impl ShrAssign<i32> for VInt8{fn shr_assign(&mut self,o:i32){*self=*self>>o;}}
pub fn min(a:VInt8,b:VInt8)->VInt8{a.zip(b,|x,y|x.min(y))}
pub fn max(a:VInt8,b:VInt8)->VInt8{a.zip(b,|x,y|x.max(y))}
pub fn clamp(a:VInt8,mn:VInt8,mx:VInt8)->VInt8{min(max(a,mn),mx)}
pub fn select(mask:VInt8,a:VInt8,b:VInt8)->VInt8{
 VInt8{v:std::array::from_fn(|i|if mask.v[i]!=0{a.v[i]}else{b.v[i]})}}
pub fn srl(a:VInt8,i:i32)->VInt8{a.map(|v|((v as u32)>>i) as i32)}
pub fn lt_mask(a:VInt8,b:VInt8)->VInt8{a.zip(b,|x,y|if x<y{-1}else{0})}
pub fn lt_scalar_mask(a:VInt8,b:i32)->VInt8{a.map(|x|if x<b{-1}else{0})}
pub fn eq_mask(a:VInt8,b:VInt8)->VInt8{a.zip(b,|x,y|if x==y{-1}else{0})}
pub fn eq_scalar_mask(a:VInt8,b:i32)->VInt8{a.map(|x|if x==b{-1}else{0})}
pub fn ge_mask(a:VInt8,b:VInt8)->VInt8{a.zip(b,|x,y|if x>=y{-1}else{0})}
pub fn ge_scalar_mask(a:VInt8,b:i32)->VInt8{a.map(|x|if x>=b{-1}else{0})}
pub fn load_vint8(v:&[i32])->VInt8{VInt8{v:std::array::from_fn(|i|v[i])}}
pub fn cast(a:VInt8)->VFloat8{VFloat8{v:a.v.map(|x|x as f32)}}
pub fn shuffle<const I:usize>(a:VInt8)->VInt8{VInt8::splat(a.v[I])}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ops(){let a=make_vint8([1,2,3,4,5,6,7,8]);
  assert_eq!(min(a,VInt8::splat(4)).v,[1,2,3,4,4,4,4,4]);
  assert_eq!(shuffle::<0>(a),VInt8::splat(1));
  assert_eq!(cast(a).v[7],8.0);}}
