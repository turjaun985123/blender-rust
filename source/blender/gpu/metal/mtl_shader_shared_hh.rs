// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_shader_shared.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub const GPU_SHADER_ATTR_TYPE_FLOAT: u32 = 0;
pub const GPU_SHADER_ATTR_TYPE_INT: u32 = 1;
pub const GPU_SHADER_ATTR_TYPE_SHORT: u32 = 2;
pub const GPU_SHADER_ATTR_TYPE_CHAR: u32 = 3;
pub const GPU_SHADER_ATTR_TYPE_VEC2: u32 = 4;
pub const GPU_SHADER_ATTR_TYPE_VEC3: u32 = 5;
pub const GPU_SHADER_ATTR_TYPE_VEC4: u32 = 6;
pub const GPU_SHADER_ATTR_TYPE_UVEC2: u32 = 7;
pub const GPU_SHADER_ATTR_TYPE_UVEC3: u32 = 8;
pub const GPU_SHADER_ATTR_TYPE_UVEC4: u32 = 9;
pub const GPU_SHADER_ATTR_TYPE_IVEC2: u32 = 10;
pub const GPU_SHADER_ATTR_TYPE_IVEC3: u32 = 11;
pub const GPU_SHADER_ATTR_TYPE_IVEC4: u32 = 12;
pub const GPU_SHADER_ATTR_TYPE_MAT3: u32 = 13;
pub const GPU_SHADER_ATTR_TYPE_MAT4: u32 = 14;
pub const GPU_SHADER_ATTR_TYPE_UCHAR_NORM: u32 = 15;
pub const GPU_SHADER_ATTR_TYPE_UCHAR2_NORM: u32 = 16;
pub const GPU_SHADER_ATTR_TYPE_UCHAR3_NORM: u32 = 17;
pub const GPU_SHADER_ATTR_TYPE_UCHAR4_NORM: u32 = 18;
pub const GPU_SHADER_ATTR_TYPE_INT1010102_NORM: u32 = 19;
pub const GPU_SHADER_ATTR_TYPE_SHORT3_NORM: u32 = 20;
pub const GPU_SHADER_ATTR_TYPE_CHAR2: u32 = 21;
pub const GPU_SHADER_ATTR_TYPE_CHAR3: u32 = 22;
pub const GPU_SHADER_ATTR_TYPE_CHAR4: u32 = 23;
pub const GPU_SHADER_ATTR_TYPE_UINT: u32 = 24;
/// (components, byte size) for a shared shader attribute type id.
pub fn attr_type_info(id:u32)->Option<(u32,u32)>{Some(match id{
    0=>( 1,4),
    1=>( 1,4),
    2=>( 1,2),
    3=>( 1,1),
    4=>( 2,8),
    5=>( 3,12),
    6=>( 4,16),
    7=>( 2,8),
    8=>( 3,12),
    9=>( 4,16),
    10=>( 2,8),
    11=>( 3,12),
    12=>( 4,16),
    13=>( 9,36),
    14=>( 16,64),
    15=>( 1,1),
    16=>( 2,2),
    17=>( 3,3),
    18=>( 4,4),
    19=>( 4,4),
    20=>( 3,6),
    21=>( 2,2),
    22=>( 3,3),
    23=>( 4,4),
    24=>( 1,4),
    _=>return None})}
pub fn attr_type_name(id:u32)->Option<&'static str>{Some(match id{
    0=>"FLOAT",
    1=>"INT",
    2=>"SHORT",
    3=>"CHAR",
    4=>"VEC2",
    5=>"VEC3",
    6=>"VEC4",
    7=>"UVEC2",
    8=>"UVEC3",
    9=>"UVEC4",
    10=>"IVEC2",
    11=>"IVEC3",
    12=>"IVEC4",
    13=>"MAT3",
    14=>"MAT4",
    15=>"UCHAR_NORM",
    16=>"UCHAR2_NORM",
    17=>"UCHAR3_NORM",
    18=>"UCHAR4_NORM",
    19=>"INT1010102_NORM",
    20=>"SHORT3_NORM",
    21=>"CHAR2",
    22=>"CHAR3",
    23=>"CHAR4",
    24=>"UINT",
    _=>return None})}
pub fn is_normalized(id:u32)->bool{matches!(id,15..=20)}
pub const GPU_SHADER_ATTR_TYPE_COUNT:u32=25;
#[cfg(test)]mod tests{use super::*;#[test]fn ids_contiguous(){for i in 0..GPU_SHADER_ATTR_TYPE_COUNT{assert!(attr_type_info(i).is_some());}assert!(attr_type_info(25).is_none());assert_eq!(GPU_SHADER_ATTR_TYPE_UINT,24);}}
