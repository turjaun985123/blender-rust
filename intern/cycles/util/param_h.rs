//! Rust conversion of upstream Blender file `intern/cycles/util/param.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/param.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenImageIO ParamValue/ustring FFI; local typedesc model";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BaseType{Unknown,Int8,Int,Float,String}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum VecSemantics{Scalar,Vec2,Vec3,Vec4,Matrix,NoSemantics}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ColorSemantics{NoSemantics,Color,Point,Vector,Normal}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct TypeDesc{pub base:BaseType,pub vec:VecSemantics,pub color:ColorSemantics,pub array_len:usize}
impl TypeDesc{pub const fn new(b:BaseType,v:VecSemantics,c:ColorSemantics)->Self{Self{base:b,vec:v,color:c,array_len:0}}
 pub const fn array(mut self,n:usize)->Self{self.array_len=n;self}}
pub const TYPE_UNKNOWN:TypeDesc=TypeDesc::new(BaseType::Unknown,VecSemantics::Scalar,ColorSemantics::NoSemantics);
pub const TYPE_FLOAT:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Scalar,ColorSemantics::NoSemantics);
pub const TYPE_INT:TypeDesc=TypeDesc::new(BaseType::Int,VecSemantics::Scalar,ColorSemantics::NoSemantics);
pub const TYPE_STRING:TypeDesc=TypeDesc::new(BaseType::String,VecSemantics::Scalar,ColorSemantics::NoSemantics);
pub const TYPE_FLOAT2:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec2,ColorSemantics::NoSemantics);
pub const TYPE_FLOAT4:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec4,ColorSemantics::NoSemantics);
pub const TYPE_COLOR:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec3,ColorSemantics::Color);
pub const TYPE_POINT:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec3,ColorSemantics::Point);
pub const TYPE_VECTOR:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec3,ColorSemantics::Vector);
pub const TYPE_NORMAL:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec3,ColorSemantics::Normal);
pub const TYPE_MATRIX:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Matrix,ColorSemantics::NoSemantics);
pub const TYPE_RGBA:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Vec4,ColorSemantics::Color);
pub const TYPE_QUATERNION:TypeDesc=TypeDesc::new(BaseType::Float,VecSemantics::Scalar,ColorSemantics::NoSemantics).array(4);
pub const PACKED_SH_MAX_COEFFICIENTS:usize=15;
pub const TYPE_PACKED_SPHERICAL_HARMONICS_REST:TypeDesc=
 TypeDesc::new(BaseType::Int8,VecSemantics::Vec3,ColorSemantics::NoSemantics).array(PACKED_SH_MAX_COEFFICIENTS);
#[derive(Clone,Debug)] pub struct ParamValue{pub name:String,pub ty:TypeDesc,pub floats:Vec<f32>,pub text:String}
pub type UString=String;
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_ne!(TYPE_QUATERNION,TYPE_FLOAT4);assert_ne!(TYPE_QUATERNION,TYPE_RGBA);}}
