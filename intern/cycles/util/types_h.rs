//! Rust conversion of upstream Blender file `intern/cycles/util/types.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// Umbrella header: re-exports the scalar/vector type aliases used by Cycles.
pub type Uchar=u8; pub type Uint=u32; pub type Ushort=u16; pub type DevicePtr=u64;
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int2{pub x:i32,pub y:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int3{pub x:i32,pub y:i32,pub z:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int4{pub x:i32,pub y:i32,pub z:i32,pub w:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uint2{pub x:u32,pub y:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uint3{pub x:u32,pub y:u32,pub z:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uint4{pub x:u32,pub y:u32,pub z:u32,pub w:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uchar2{pub x:u8,pub y:u8}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uchar3{pub x:u8,pub y:u8,pub z:u8}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Uchar4{pub x:u8,pub y:u8,pub z:u8,pub w:u8}
pub type Spectrum=Float3;
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(std::mem::size_of::<Float4>(),16);}}
