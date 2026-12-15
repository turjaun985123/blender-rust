//! Rust port of Bullet LinearMath `btScalar.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btScalar.h";
pub const ORIGINAL_LINES: u32 = 832;
pub const STATUS: &str = "written-partial: platform SIMD macro layer, btInfMaskConverter and aligned-allocator macros unported; scalar config/math implemented";

/// btScalar configuration: single precision by default in Blender's
/// Bullet build (BT_USE_DOUBLE_PRECISION off).
pub type BtScalar=f32;
pub const BT_BULLET_VERSION:i32=289;
pub const SIMD_EPSILON:BtScalar=f32::EPSILON;
pub const SIMD_INFINITY:BtScalar=f32::INFINITY;
pub const SIMD_PI:BtScalar=std::f32::consts::PI;
pub const SIMD_2_PI:BtScalar=std::f32::consts::TAU;
pub const SIMD_HALF_PI:BtScalar=std::f32::consts::FRAC_PI_2;
pub const SIMD_RADS_PER_DEG:BtScalar=std::f32::consts::PI/180.0;
pub const SIMD_DEGS_PER_RAD:BtScalar=180.0/std::f32::consts::PI;
pub const BT_LARGE_FLOAT:BtScalar=1e18;
pub fn bt_sqrt(x:BtScalar)->BtScalar{x.sqrt()}
pub fn bt_fabs(x:BtScalar)->BtScalar{x.abs()}
pub fn bt_cos(x:BtScalar)->BtScalar{x.cos()}
pub fn bt_sin(x:BtScalar)->BtScalar{x.sin()}
pub fn bt_tan(x:BtScalar)->BtScalar{x.tan()}
pub fn bt_acos(x:BtScalar)->BtScalar{x.clamp(-1.0,1.0).acos()}
pub fn bt_asin(x:BtScalar)->BtScalar{x.clamp(-1.0,1.0).asin()}
pub fn bt_atan(x:BtScalar)->BtScalar{x.atan()}
pub fn bt_atan2(y:BtScalar,x:BtScalar)->BtScalar{y.atan2(x)}
pub fn bt_exp(x:BtScalar)->BtScalar{x.exp()}
pub fn bt_log(x:BtScalar)->BtScalar{x.ln()}
pub fn bt_pow(x:BtScalar,y:BtScalar)->BtScalar{x.powf(y)}
pub fn bt_fmod(x:BtScalar,y:BtScalar)->BtScalar{x%y}
pub fn bt_ceil(x:BtScalar)->BtScalar{x.ceil()}
pub fn bt_floor(x:BtScalar)->BtScalar{x.floor()}
pub fn bt_is_finite(x:BtScalar)->bool{x.is_finite()}
pub fn bt_equal(a:BtScalar,b:BtScalar)->bool{(a-b).abs()<=SIMD_EPSILON}
pub fn bt_greater_equal(a:BtScalar,b:BtScalar)->bool{a+SIMD_EPSILON>=b}
pub fn bt_less_equal(a:BtScalar,b:BtScalar)->bool{a<=b+SIMD_EPSILON}
pub fn bt_rs_sqrt(x:BtScalar)->BtScalar{
 if x>0.0{1.0/x.sqrt()}else{0.0}}
pub fn bt_reciprocal(x:BtScalar)->BtScalar{
 if x!=0.0{1.0/x}else{0.0}}
pub fn bt_degrees_to_radians(deg:BtScalar)->BtScalar{deg*SIMD_RADS_PER_DEG}
pub fn bt_radians_to_degrees(rad:BtScalar)->BtScalar{rad*SIMD_DEGS_PER_RAD}
pub fn bt_normalize_angle(angle:BtScalar)->BtScalar{
 let mut a=angle%SIMD_2_PI;
 if a>SIMD_PI{a-=SIMD_2_PI;}else if a<-SIMD_PI{a+=SIMD_2_PI;}
 a}
pub fn bt_lerp(a:BtScalar,b:BtScalar,t:BtScalar)->BtScalar{a+(b-a)*t}
pub fn bt_clamp(x:BtScalar,lo:BtScalar,hi:BtScalar)->BtScalar{x.clamp(lo,hi)}
/// btTypedObject: type tag carried by serializable objects.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct BtTypedObject{pub object_type:i32}
impl BtTypedObject{
 pub fn new(object_type:i32)->Self{Self{object_type}}
 pub fn object_type(&self)->i32{self.object_type}}
/// Alignment the original requests for SIMD types.
pub const BT_ALIGNMENT:usize=16;
pub fn bt_aligned_size(size:usize)->usize{
 (size+BT_ALIGNMENT-1)&!(BT_ALIGNMENT-1)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn scalar_helpers(){
  assert!((bt_degrees_to_radians(180.0)-SIMD_PI).abs()<1e-6);
  assert!((bt_normalize_angle(3.0*SIMD_PI)+SIMD_PI).abs()<1e-5
        ||(bt_normalize_angle(3.0*SIMD_PI)-SIMD_PI).abs()<1e-5);
  assert_eq!(bt_aligned_size(17),32);
  assert!(bt_equal(1.0,1.0+SIMD_EPSILON/2.0));
  assert_eq!(BT_BULLET_VERSION,289);}}
