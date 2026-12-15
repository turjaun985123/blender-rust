//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_random_value.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_random_value.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 261;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU shader variants omitted; seeded CPU generator for all data types implemented";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeRandomValue";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Random Value";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Output a randomized value";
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
 SocketDecl{name:"Min",identifier:"Min",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Max",identifier:"Max",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Min",identifier:"Min",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Max",identifier:"Max",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Min",identifier:"Min",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Max",identifier:"Max",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Probability",identifier:"Probability",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"ID",identifier:"ID",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Seed",identifier:"Seed",kind:SocketKind::Int,direction:Direction::Input},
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
pub enum RandomDataType{Float,Int,Vector,Bool,Color,Rotation}
/// Splitmix64 stream keyed by (id, seed): stateless per-element random,
/// as in the node where ID+Seed determine the value.
pub fn random_u64(id:i32,seed:i32)->u64{
 let mut z=((seed as u32 as u64)<<32)|(id as u32 as u64);
 z=z.wrapping_add(0x9E3779B97F4A7C15);
 z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);
 z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);
 z^(z>>31)}
pub fn random_unit(id:i32,seed:i32)->f32{
 // Top 24 bits -> [0,1)
 ((random_u64(id,seed)>>40)as f32)/(1u32<<24)as f32}
pub fn random_float(min:f32,max:f32,id:i32,seed:i32)->f32{
 min+(max-min)*random_unit(id,seed)}
pub fn random_int(min:i32,max:i32,id:i32,seed:i32)->i32{
 if max<=min{return min;}
 let span=(max as i64-min as i64+1)as u64;
 min+(random_u64(id,seed)%span)as i32}
pub fn random_vector(min:[f32;3],max:[f32;3],id:i32,seed:i32)->[f32;3]{
 [random_float(min[0],max[0],id,seed),
  random_float(min[1],max[1],id,seed.wrapping_add(1)),
  random_float(min[2],max[2],id,seed.wrapping_add(2))]}
pub fn random_bool(probability:f32,id:i32,seed:i32)->bool{
 random_unit(id,seed)<probability.clamp(0.0,1.0)}
pub fn random_color(id:i32,seed:i32)->[f32;4]{
 [random_unit(id,seed),random_unit(id,seed.wrapping_add(1)),
  random_unit(id,seed.wrapping_add(2)),1.0]}
pub fn random_rotation(id:i32,seed:i32)->[f32;4]{
 // Uniform random quaternion (Shoemake) from three unit values.
 let u1=random_unit(id,seed);let u2=random_unit(id,seed.wrapping_add(1));
 let u3=random_unit(id,seed.wrapping_add(2));
 let (a,b)=((1.0-u1).sqrt(),u1.sqrt());
 let t1=2.0*std::f32::consts::PI*u2;let t2=2.0*std::f32::consts::PI*u3;
 [b*t2.cos(),a*t1.sin(),a*t1.cos(),b*t2.sin()]}
#[derive(Clone,Copy,Debug)]
pub struct RandomInputs{pub id:i32,pub seed:i32}
impl Default for RandomInputs{fn default()->Self{Self{id:0,seed:0}}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn ranges_and_determinism(){
  for id in 0..100{
   let v=random_float(2.0,3.0,id,7);assert!((2.0..=3.0).contains(&v));
   let i=random_int(0,100,id,7);assert!((0..=100).contains(&i));}
  assert_eq!(random_float(0.0,1.0,5,5),random_float(0.0,1.0,5,5));
  assert!(random_bool(1.0,0,0));assert!(!random_bool(0.0,0,0));
  let q=random_rotation(3,3);
  let l: f32=q.iter().map(|c|c*c).sum();
  assert!((l-1.0).abs()<1e-5);}
}
