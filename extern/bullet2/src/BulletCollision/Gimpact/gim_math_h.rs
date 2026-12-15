//! GImpact scalar types, constants and math helpers
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_math.h";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";
pub type Scalar = f32;

pub type GReal=Scalar; pub type GReal2=f64; pub type GInt=i32; pub type GUInt=u32;
pub type GShort=i16; pub type GUShort=u16; pub type GInt64=i64; pub type GUInt64=u64;
pub const G_PI:Scalar=3.14159265; pub const G_HALF_PI:Scalar=1.5707963;
pub const G_TWO_PI:Scalar=6.2831853; pub const G_ROOT3:Scalar=1.73205; pub const G_ROOT2:Scalar=1.41421;
pub const G_UINT_INFINITY:u32=0xffff_ffff; pub const G_REAL_INFINITY:Scalar=f32::MAX;
pub const G_SIGN_BITMASK:u32=0x8000_0000; pub const G_EPSILON:Scalar=1.1920929e-7;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum GimScalarTypes{Real=0,Real2=1,Int=2,UInt=3,Short=4,UShort=5,Int64=6,UInt64=7}
impl GimScalarTypes{pub fn size(self)->usize{match self{Self::Real|Self::Int|Self::UInt=>4,Self::Real2|Self::Int64|Self::UInt64=>8,Self::Short|Self::UShort=>2}}
 pub fn is_integer(self)->bool{matches!(self,Self::Int|Self::UInt|Self::Short|Self::UShort|Self::Int64|Self::UInt64)}}
pub fn deg_to_rad(x:Scalar)->Scalar{x*G_PI/180.0}
pub fn rad_to_deg(x:Scalar)->Scalar{x*180.0/G_PI}
pub fn gim_ir(x:Scalar)->u32{x.to_bits()}
pub fn gim_sir(x:Scalar)->i32{x.to_bits() as i32}
pub fn gim_air(x:Scalar)->u32{x.to_bits()&0x7fff_ffff}
pub fn gim_fr(x:u32)->Scalar{ f32::from_bits(x)}
pub fn gim_max(a:Scalar,b:Scalar)->Scalar{if a<b{b}else{a}}
pub fn gim_min(a:Scalar,b:Scalar)->Scalar{if a>b{b}else{a}}
pub fn gim_max3(a:Scalar,b:Scalar,c:Scalar)->Scalar{gim_max(a,gim_max(b,c))}
pub fn gim_min3(a:Scalar,b:Scalar,c:Scalar)->Scalar{gim_min(a,gim_min(b,c))}
pub fn gim_is_zero(v:Scalar)->bool{v<G_EPSILON&&v>-G_EPSILON}
pub fn gim_is_negative(v:Scalar)->bool{v<=-G_EPSILON}
pub fn gim_is_positive(v:Scalar)->bool{v>=G_EPSILON}
pub fn gim_near_equal(a:Scalar,b:Scalar)->bool{gim_is_zero(a-b)}
pub fn gim_clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.clamp(lo,hi)}
pub fn gim_greater(x:Scalar,y:Scalar)->bool{x.abs()>y}
pub fn gim_inv_sqrt(f:Scalar)->Scalar{if f>0.0{1.0/f.sqrt()}else{0.0}}
pub fn gim_sqrt(f:Scalar)->Scalar{if f>0.0{f.sqrt()}else{0.0}}
/// Fast inverse sqrt (bit hack + one Newton step), as upstream optional path.
pub fn gim_inv_sqrt_fast(f:Scalar)->Scalar{if f<=0.0{return 0.0;}let mut i=0x5f3759dfu32-(f.to_bits()>>1);let mut y=f32::from_bits(i);y=y*(1.5-0.5*f*y*y);i=y.to_bits();let _=i;y}
pub fn gim_swap<T>(a:&mut T,b:&mut T){std::mem::swap(a,b);}
#[cfg(test)] mod tests{use super::*;#[test]fn helpers(){assert!(gim_near_equal(deg_to_rad(180.0),G_PI)||(deg_to_rad(180.0)-G_PI).abs()<1e-6);assert_eq!(gim_clamp(5.0,0.0,1.0),1.0);assert!((gim_inv_sqrt_fast(4.0)-0.5).abs()<0.01);}}
