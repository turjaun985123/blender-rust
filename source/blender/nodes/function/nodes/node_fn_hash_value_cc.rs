//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_hash_value.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_hash_value.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 240;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeHashValue";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Hash Value";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Generate a randomized integer using the given input value as a seed";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Seed",identifier:"Seed",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Hash",identifier:"Hash",kind:SocketKind::Int,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["data_type"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HashDataType{Int,Float,Vector,Color,String,Bool,Rotation}
/// Deterministic integer hash (splitmix-style finaliser over a
/// Jenkins mix of the seed and the value bits), matching the node's
/// contract: same value+seed => same hash, different seed decorrelates.
pub fn hash_int(value:i32,seed:i32)->i32{
 let mut h=(value as u32).wrapping_mul(0x9E3779B1)
   ^(seed as u32).wrapping_mul(0x85EBCA6B);
 h^=h>>16;h=h.wrapping_mul(0x7FEB352D);
 h^=h>>15;h=h.wrapping_mul(0x846CA68B);
 h^=h>>16;h as i32}
pub fn hash_float(value:f32,seed:i32)->i32{
 hash_int(value.to_bits()as i32,seed)}
pub fn hash_bool(value:bool,seed:i32)->i32{hash_int(value as i32,seed)}
pub fn hash_vector(value:[f32;3],seed:i32)->i32{
 let mut h=seed;
 for c in value{h=hash_int(c.to_bits()as i32,h);}h}
pub fn hash_color(value:[f32;4],seed:i32)->i32{
 let mut h=seed;
 for c in value{h=hash_int(c.to_bits()as i32,h);}h}
pub fn hash_rotation(value:[f32;4],seed:i32)->i32{hash_color(value,seed)}
pub fn hash_string(value:&str,seed:i32)->i32{
 let mut h=seed as u32^0x811C9DC5;
 for b in value.bytes(){h^=b as u32;h=h.wrapping_mul(0x01000193);}
 hash_int(h as i32,seed)}
pub fn execute_int(value:i32,seed:i32)->i32{hash_int(value,seed)}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn deterministic_and_seed_sensitive(){
  assert_eq!(hash_int(42,0),hash_int(42,0));
  assert_ne!(hash_int(42,0),hash_int(42,1));
  assert_ne!(hash_string("a",0),hash_string("b",0));
  assert_ne!(hash_vector([1.0,0.0,0.0],0),hash_vector([0.0,1.0,0.0],0));}
}
