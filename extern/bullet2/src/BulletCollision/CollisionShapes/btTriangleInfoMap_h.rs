//! Port of upstream Blender file `extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleInfoMap.h` (Bullet Physics, zlib license;
//! Copyright (c) 2003-2014 Erwin Coumans et al. — see extern/bullet2 LICENSE).
//! Original logic reimplemented in Rust; no verbatim C/C++ copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionShapes/btTriangleInfoMap.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 238;

/// Conversion status of this file.
pub const STATUS: &str = "written";
//! btTriangleInfoMap: edge connectivity flags + epsilons for internal edge correction.
use std::collections::HashMap;
pub mod triangle_info_flags{
 pub const V1V2_CONVEX:u32=1;pub const V2V3_CONVEX:u32=2;pub const V3V1_CONVEX:u32=4;
 pub const V1V2_FLAT:u32=8;pub const V2V3_FLAT:u32=16;pub const V3V1_FLAT:u32=32;
 pub const V1V2_SWAP_NORMALB:u32=64;pub const V2V3_SWAP_NORMALB:u32=128;pub const V3V1_SWAP_NORMALB:u32=256;}
#[derive(Clone,Copy,Debug,Default)] pub struct BtTriangleInfo{pub flags:u32}
impl BtTriangleInfo{
 pub fn is_edge_convex(&self,edge:usize)->bool{
  let mask=match edge{0=>triangle_info_flags::V1V2_CONVEX,1=>triangle_info_flags::V2V3_CONVEX,_=>triangle_info_flags::V3V1_CONVEX};
  self.flags&mask!=0}
 pub fn is_edge_flat(&self,edge:usize)->bool{
  let mask=match edge{0=>triangle_info_flags::V1V2_FLAT,1=>triangle_info_flags::V2V3_FLAT,_=>triangle_info_flags::V3V1_FLAT};
  self.flags&mask!=0}}
#[derive(Clone,Debug)] pub struct BtTriangleInfoMap{
 pub convex_epsilon:f32,pub planar_epsilon:f32,pub equal_vertex_threshold:f32,
 pub edge_distance_threshold:f32,pub max_edge_angle_threshold:f32,pub zero_area_threshold:f32,
 pub info:HashMap<(i32,i32),BtTriangleInfo>}
impl Default for BtTriangleInfoMap{
 fn default()->Self{Self{convex_epsilon:0.0,planar_epsilon:0.0001,equal_vertex_threshold:0.0001,
  edge_distance_threshold:0.0,max_edge_angle_threshold:std::f32::consts::FRAC_PI_2,
  zero_area_threshold:0.0001,info:HashMap::new()}}}
impl BtTriangleInfoMap{
 pub fn new()->Self{Self::default()}
 pub fn insert(&mut self,part:i32,triangle:i32,info:BtTriangleInfo){self.info.insert((part,triangle),info);}
 pub fn get(&self,part:i32,triangle:i32)->Option<BtTriangleInfo>{self.info.get(&(part,triangle)).copied()}
 pub fn clear(&mut self){self.info.clear();}
 pub fn num_entries(&self)->usize{self.info.len()}
 /// Classify an edge by dihedral angle between adjacent face normals.
 pub fn classify_edge(&self,normal_a:[f32;3],normal_b:[f32;3])->(bool,bool){
  let d=(normal_a[0]*normal_b[0]+normal_a[1]*normal_b[1]+normal_a[2]*normal_b[2]).clamp(-1.0,1.0);
  let angle=d.acos();
  let flat=angle<self.planar_epsilon||(1.0-d)<self.planar_epsilon;
  let convex=d<self.convex_epsilon&&angle<=self.max_edge_angle_threshold;
  (convex,flat)}
}
#[derive(Clone,Debug)] pub struct BtTriangleInfoMapData{
 pub convex_epsilon:f32,pub planar_epsilon:f32,pub equal_vertex_threshold:f32,
 pub edge_distance_threshold:f32,pub zero_area_threshold:f32,
 pub keys:Vec<(i32,i32)>,pub values:Vec<BtTriangleInfo>}
impl BtTriangleInfoMap{
 pub fn serialize_data(&self)->BtTriangleInfoMapData{
  BtTriangleInfoMapData{convex_epsilon:self.convex_epsilon,planar_epsilon:self.planar_epsilon,
   equal_vertex_threshold:self.equal_vertex_threshold,edge_distance_threshold:self.edge_distance_threshold,
   zero_area_threshold:self.zero_area_threshold,
   keys:self.info.keys().copied().collect(),values:self.info.values().copied().collect()}}
 pub fn deserialize_data(&mut self,data:BtTriangleInfoMapData){
  self.convex_epsilon=data.convex_epsilon;self.planar_epsilon=data.planar_epsilon;
  self.equal_vertex_threshold=data.equal_vertex_threshold;
  self.edge_distance_threshold=data.edge_distance_threshold;
  self.zero_area_threshold=data.zero_area_threshold;
  self.info=data.keys.into_iter().zip(data.values).collect();}}
#[cfg(test)] mod tests{use super::*;#[test] fn info_map(){let mut m=BtTriangleInfoMap::new();m.insert(0,3,BtTriangleInfo{flags:triangle_info_flags::V1V2_CONVEX});assert!(m.get(0,3).unwrap().is_edge_convex(0));let (convex,flat)=m.classify_edge([0.0,1.0,0.0],[0.0,1.0,0.0]);assert!(flat&&!convex);}}
