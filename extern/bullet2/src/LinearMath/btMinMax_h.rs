//! Rust port of Bullet LinearMath `btMinMax.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btMinMax.h";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

/// btMinMax helpers (btMin/btMax/btClamp and in-place variants).
pub fn bt_min<T:PartialOrd>(a:T,b:T)->T{if a<b{a}else{b}}
pub fn bt_max<T:PartialOrd>(a:T,b:T)->T{if a>b{a}else{b}}
pub fn bt_clamp<T:PartialOrd>(x:T,lo:T,hi:T)->T{
 if x<lo{lo}else if x>hi{hi}else{x}}
pub fn bt_set_min<T:PartialOrd+Copy>(x:&mut T,y:T){if y<*x{*x=y;}}
pub fn bt_set_max<T:PartialOrd+Copy>(x:&mut T,y:T){if y>*x{*x=y;}}
pub fn bt_min3<T:PartialOrd>(a:T,b:T,c:T)->T{bt_min(bt_min(a,b),c)}
pub fn bt_max3<T:PartialOrd>(a:T,b:T,c:T)->T{bt_max(bt_max(a,b),c)}
/// NaN-propagating clamp for scalars (physics margins).
pub fn clamp_scalar(x:f32,lo:f32,hi:f32)->f32{
 if x.is_nan(){x}else{bt_clamp(x,lo,hi)}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn helpers(){assert_eq!(bt_min(2,3),2);assert_eq!(bt_max(2.0,3.0),3.0);
  assert_eq!(bt_clamp(5,0,3),3);let mut x=1;bt_set_max(&mut x,9);assert_eq!(x,9);
  bt_set_min(&mut x,4);assert_eq!(x,4);assert_eq!(bt_max3(1,7,3),7);}}
/// Element-wise min/max over slices (btVector3 component use).
pub fn bt_min_slice(a:&[f32],b:&[f32])->Vec<f32>{
 a.iter().zip(b).map(|(x,y)|x.min(*y)).collect()}
pub fn bt_max_slice(a:&[f32],b:&[f32])->Vec<f32>{
 a.iter().zip(b).map(|(x,y)|x.max(*y)).collect()}
pub fn bt_swap<T>(a:&mut T,b:&mut T){std::mem::swap(a,b);}
